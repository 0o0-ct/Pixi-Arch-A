#!/usr/bin/env bash
# Compila e instala el mezclador GTK4 desde el workspace de Pixi-Arch-A.
set -euo pipefail

SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
REPO_DIR="$(cd -- "$SCRIPT_DIR/.." && pwd)"
PACKAGE_DIR="$REPO_DIR/packages"
INSTALL_DIR="${HOME}/.local/bin"
LOG="$REPO_DIR/Install-Logs/install-$(date +%d-%H%M%S)_glass-audio.log"

mkdir -p "$REPO_DIR/Install-Logs"

if ! command -v cargo >/dev/null 2>&1; then
    printf '[ERROR] No se encontró Cargo. Instala el paquete rust y vuelve a ejecutar este instalador.\n' | tee -a "$LOG" >&2
    exit 1
fi

mkdir -p "$INSTALL_DIR"
printf 'Compilando glass-audio desde %s...\n' "$PACKAGE_DIR" | tee -a "$LOG"
if ! cargo build --release --manifest-path "$PACKAGE_DIR/Cargo.toml" -p glass-audio 2>&1 | tee -a "$LOG"; then
    printf '[ERROR] Falló la compilación de glass-audio; se conserva cualquier versión instalada previamente.\n' | tee -a "$LOG" >&2
    exit 1
fi

if [ ! -x "$PACKAGE_DIR/target/release/glass-audio" ]; then
    printf '[ERROR] La compilación terminó sin generar el ejecutable esperado.\n' | tee -a "$LOG" >&2
    exit 1
fi

install -m 755 "$PACKAGE_DIR/target/release/glass-audio" "$INSTALL_DIR/glass-audio"
printf '[OK] Instalado: %s/glass-audio\n' "$INSTALL_DIR" | tee -a "$LOG"
printf '[OK] Abre el mezclador desde el icono de audio de Waybar o ejecuta: %s/glass-audio\n' "$INSTALL_DIR" | tee -a "$LOG"
