#!/usr/bin/env bash
# =============================================================================
#  auto-upload.sh — Sube los cambios pendientes de un repo git, UN archivo por
#  commit, esperando unos segundos entre cada uno.
#
#  Se ejecuta SOLO cuando tú lo lanzas (no deja nada corriendo en segundo plano).
#
#  Uso (desde cualquier carpeta dentro del proyecto):
#    ./auto-upload.sh              # sube todo lo pendiente (pide confirmación)
#    ./auto-upload.sh -n           # simulación: muestra qué haría, sin tocar nada
#    ./auto-upload.sh -w 10 -y     # espera 10 s entre archivos, sin preguntar
#    ./auto-upload.sh -h           # ayuda
# =============================================================================

set -u
set -o pipefail

# ---------------------------- CONFIGURACIÓN ----------------------------------
WAIT="${WAIT:-60}"               # segundos de espera entre archivos
REMOTE="${REMOTE:-origin}"       # remoto
BRANCH="${BRANCH:-}"             # vacío = la rama en la que estás (no crea ramas)
PREFIX_ADD="chore: añadir"       # archivo nuevo
PREFIX_UPDATE="chore: actualizar" # archivo modificado
PREFIX_DEL="chore: eliminar"     # archivo borrado
LOG_NAME="auto-upload.log"       # se guarda en la raíz del repo
AUTO_GITIGNORE=1                 # 1 = añade el log y temporales a .gitignore
MAX_MB=95                        # archivos más grandes se saltan (GitHub rechaza >100 MB)
RETRY_WAIT="${RETRY_WAIT:-20}"   # espera antes de reintentar un push fallido
# -----------------------------------------------------------------------------

DRY_RUN=0
ASSUME_YES=0
LOG_FILE=""

# Colores solo si la salida es una terminal
if [ -t 1 ]; then
  RED=$'\e[31m'; GRN=$'\e[32m'; YEL=$'\e[33m'; CYN=$'\e[36m'; RST=$'\e[0m'
else
  RED=""; GRN=""; YEL=""; CYN=""; RST=""
fi

log() { # log NIVEL mensaje...
  local lvl=$1; shift
  local ts color=""
  ts=$(date '+%F %T')
  case $lvl in
    OK) color=$GRN ;; WARN|SKIP) color=$YEL ;; ERROR) color=$RED ;; DRY|INFO) color=$CYN ;;
  esac
  printf '%s[%s] %-5s %s%s\n' "$color" "$ts" "$lvl" "$*" "$RST"
  if [ -n "$LOG_FILE" ] && [ "$DRY_RUN" -eq 0 ]; then
    printf '[%s] %-5s %s\n' "$ts" "$lvl" "$*" >>"$LOG_FILE"
  fi
}

die() { printf '%s[ERROR] %s%s\n' "$RED" "$*" "$RST" >&2; exit 1; }

usage() {
  cat <<EOF
Uso: ${0##*/} [opciones]

  -w SEG   segundos de espera entre archivos (def: $WAIT)
  -r NOMBRE remoto (def: $REMOTE)
  -b RAMA  rama a la que subir (def: la rama actual)
  -n       simulación (dry-run): no modifica nada
  -y       no pedir confirmación
  -g       no tocar .gitignore
  -h       esta ayuda
EOF
}

while getopts ":w:r:b:nygh" opt; do
  case $opt in
    w) WAIT=$OPTARG ;;
    r) REMOTE=$OPTARG ;;
    b) BRANCH=$OPTARG ;;
    n) DRY_RUN=1 ;;
    y) ASSUME_YES=1 ;;
    g) AUTO_GITIGNORE=0 ;;
    h) usage; exit 0 ;;
    :) die "La opción -$OPTARG necesita un valor." ;;
    *) usage; exit 1 ;;
  esac
done

case $WAIT in ''|*[!0-9]*) die "-w debe ser un número entero (segundos)." ;; esac

# Los nombres de archivo se tratan literalmente (sin comodines de git)
export GIT_LITERAL_PATHSPECS=1

# ---------------------------- VERIFICACIONES ---------------------------------
command -v git >/dev/null 2>&1 || die "Git no está instalado."

ROOT=$(git rev-parse --show-toplevel 2>/dev/null) \
  || die "Esta carpeta no es un repositorio git."
cd "$ROOT" || die "No pude entrar a $ROOT"
LOG_FILE="$ROOT/$LOG_NAME"

git remote get-url "$REMOTE" >/dev/null 2>&1 \
  || die "El remoto '$REMOTE' no está configurado."

if [ -z "$BRANCH" ]; then
  BRANCH=$(git symbolic-ref --short -q HEAD) \
    || die "Estás en 'detached HEAD'. Cambia a una rama o usa -b RAMA."
fi

# No arrancar si hay un rebase/merge a medias
GIT_DIR_ABS=$(git rev-parse --absolute-git-dir)
if [ -d "$GIT_DIR_ABS/rebase-merge" ] || [ -d "$GIT_DIR_ABS/rebase-apply" ] \
   || [ -f "$GIT_DIR_ABS/MERGE_HEAD" ]; then
  die "Hay un rebase/merge sin terminar. Resuélvelo primero."
fi

# ----------------------------- .gitignore ------------------------------------
add_ignore() {
  grep -qxF -- "$1" .gitignore 2>/dev/null && return 0
  if [ "$DRY_RUN" -eq 1 ]; then
    log DRY ".gitignore += $1"
    return 0
  fi
  # asegurar salto de línea final antes de añadir
  if [ -s .gitignore ] && [ -n "$(tail -c1 .gitignore)" ]; then echo >> .gitignore; fi
  printf '%s\n' "$1" >> .gitignore
  log INFO ".gitignore += $1"
}

if [ "$AUTO_GITIGNORE" -eq 1 ]; then
  add_ignore "build_err.txt"
  add_ignore "session-*.md"
  add_ignore "$LOG_NAME"
fi

# ------------------------ LISTA DE ARCHIVOS PENDIENTES -----------------------
# modificados + borrados + nuevos (sin ignorados) + ya en el índice; sin duplicados
mapfile -d '' FILES < <(
  {
    git ls-files -z -m -d -o --exclude-standard
    git diff --cached --name-only --no-renames -z
  } | sort -zu
)
TOTAL=${#FILES[@]}

if [ "$TOTAL" -eq 0 ]; then
  log INFO "Sin archivos pendientes. Nada que subir."
  exit 0
fi

fmt_time() { # segundos -> "Xm Ys"
  local s=$1
  printf '%dm %02ds' $((s / 60)) $((s % 60))
}

echo
echo "========================================"
echo "  Auto-Uploader (manual)"
echo "  Repo:   $ROOT"
echo "  Rama:   $REMOTE/$BRANCH"
echo "  Pendientes: $TOTAL archivo(s)"
echo "  Espera entre archivos: ${WAIT}s  (~$(fmt_time $((TOTAL * WAIT))) en total)"
[ "$DRY_RUN" -eq 1 ] && echo "  MODO SIMULACIÓN: no se modifica nada"
echo "========================================"
SHOW=15
for ((i = 0; i < TOTAL && i < SHOW; i++)); do printf '  - %s\n' "${FILES[i]}"; done
[ "$TOTAL" -gt "$SHOW" ] && printf '  ... y %d más\n' $((TOTAL - SHOW))
echo

if [ "$DRY_RUN" -eq 0 ] && [ "$ASSUME_YES" -eq 0 ]; then
  read -r -p "¿Subir ahora? [s/N] " ans
  case ${ans,,} in
    s|si|sí|y|yes) ;;
    *) echo "Cancelado."; exit 0 ;;
  esac
fi

# ------------------------------- RESUMEN -------------------------------------
N_OK=0; N_SKIP=0; N_ERR=0; DONE=0

summary() {
  echo
  echo "========================================"
  if [ "$DRY_RUN" -eq 1 ]; then
    echo "  Simulados: $N_OK   Saltados: $N_SKIP   Con error: $N_ERR"
  else
    echo "  Subidos: $N_OK   Saltados: $N_SKIP   Con error: $N_ERR"
  fi
  [ "$DRY_RUN" -eq 0 ] && echo "  Log: $LOG_FILE"
  echo "========================================"
}

on_interrupt() {
  echo
  log WARN "Cancelado por el usuario."
  summary
  exit 130
}
trap on_interrupt INT TERM

# ------------------------------- SUBIR UN ARCHIVO ----------------------------
# Códigos de retorno: 0 = subido, 1 = saltado, 2 = error en este archivo,
#                     3 = error fatal (se detiene todo)
upload_file() {
  local f=$1 prefix msg out size

  # Mensaje según el tipo de cambio
  if [ ! -e "$f" ] && [ ! -L "$f" ]; then
    prefix=$PREFIX_DEL
  elif git cat-file -e "HEAD:$f" 2>/dev/null; then
    prefix=$PREFIX_UPDATE
  else
    prefix=$PREFIX_ADD
  fi
  msg="$prefix $f"

  # Archivos demasiado grandes
  if [ -f "$f" ]; then
    size=$(stat -c %s -- "$f" 2>/dev/null || echo 0)
    if [ "$size" -gt $((MAX_MB * 1024 * 1024)) ]; then
      log WARN "   [SKIP] pesa más de ${MAX_MB} MB (GitHub lo rechazaría)."
      return 1
    fi
  fi

  if [ "$DRY_RUN" -eq 1 ]; then
    log DRY "   commit: $msg"
    return 0
  fi

  if [ -e "$f" ] || [ -L "$f" ]; then
    out=$(git add -A -- "$f" 2>&1)
  else
    # archivo borrado (o renombrado y ya en el índice): registrar el borrado
    out=$(git rm -q --cached --ignore-unmatch -- "$f" 2>&1)
  fi
  if [ $? -ne 0 ]; then
    log ERROR "   git add falló: $out"
    return 2
  fi

  if git diff --cached --quiet -- "$f"; then
    log SKIP "   sin cambios reales."
    return 1
  fi

  # "-- archivo" => solo commitea ESTE archivo, aunque haya otros en el índice
  if ! out=$(git commit -q -m "$msg" -- "$f" 2>&1); then
    log ERROR "   git commit falló: $out"
    return 2
  fi
  log OK "   commit: $msg"

  if out=$(git push -q "$REMOTE" "$BRANCH" 2>&1); then
    log OK "   push OK."
    return 0
  fi

  log WARN "   push falló, reintentando con pull --rebase en ${RETRY_WAIT}s..."
  printf '%s\n' "$out" >>"$LOG_FILE"
  sleep "$RETRY_WAIT"

  # --autostash: hay otros archivos pendientes, sin esto el pull --rebase se negaría
  if ! out=$(git pull --rebase --autostash -q "$REMOTE" "$BRANCH" 2>&1); then
    printf '%s\n' "$out" >>"$LOG_FILE"
    git rebase --abort >/dev/null 2>&1
    log ERROR "   pull --rebase falló (posible conflicto). Requiere intervención manual."
    return 3
  fi

  if ! out=$(git push -q "$REMOTE" "$BRANCH" 2>&1); then
    printf '%s\n' "$out" >>"$LOG_FILE"
    log ERROR "   push definitivo falló. Requiere intervención manual."
    return 3
  fi
  log OK "   push OK (tras rebase)."
  return 0
}

# ------------------------------- BUCLE PRINCIPAL -----------------------------
log INFO "===== INICIO (manual) — $TOTAL archivo(s) ====="

for f in "${FILES[@]}"; do
  DONE=$((DONE + 1))
  log INFO "[$DONE/$TOTAL] $f"

  upload_file "$f"
  rc=$?

  case $rc in
    0) N_OK=$((N_OK + 1)) ;;
    1) N_SKIP=$((N_SKIP + 1)) ;;
    2) N_ERR=$((N_ERR + 1)) ;;
    3) N_ERR=$((N_ERR + 1))
       log ERROR "Se detiene el proceso. Revisa: $LOG_FILE"
       summary
       exit 1 ;;
  esac

  # Esperar solo si se subió algo y quedan más archivos
  if [ "$rc" -eq 0 ] && [ "$DONE" -lt "$TOTAL" ] && [ "$WAIT" -gt 0 ] && [ "$DRY_RUN" -eq 0 ]; then
    log INFO "   esperando ${WAIT}s... (Ctrl+C para cancelar)"
    sleep "$WAIT"
  fi
done

log INFO "===== FIN ====="
summary
[ "$N_ERR" -eq 0 ]
