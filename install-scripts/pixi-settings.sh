#!/usr/bin/env bash
# Instala el Gestor de Ajustes de Pixi-Arch-A para el usuario actual.

set -euo pipefail

SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
REPO_DIR="$(cd -- "$SCRIPT_DIR/.." && pwd)"
PACKAGE_DIR="$REPO_DIR/settings-manager"
INSTALL_DIR="$HOME/.local/bin"
LOG_DIR="$REPO_DIR/Install-Logs"
LOG="$LOG_DIR/install-$(date +%d-%H%M%S)_pixi-settings.log"

mkdir -p "$LOG_DIR" "$INSTALL_DIR"

if ! command -v cargo >/dev/null 2>&1; then
    printf '[ERROR] No se encontró Cargo; instala Rust y vuelve a intentarlo.\n' | tee -a "$LOG" >&2
    exit 1
fi

if ! cargo build --release --manifest-path "$PACKAGE_DIR/Cargo.toml" --bin pixi-settings 2>&1 | tee -a "$LOG"; then
    printf '[ERROR] Falló la compilación del Gestor de Ajustes.\n' | tee -a "$LOG" >&2
    exit 1
fi

BUILT_BIN="$PACKAGE_DIR/target/release/pixi-settings"
if [ ! -x "$BUILT_BIN" ]; then
    printf '[ERROR] No se generó el ejecutable esperado: %s\n' "$BUILT_BIN" | tee -a "$LOG" >&2
    exit 1
fi

install -m 755 "$BUILT_BIN" "$INSTALL_DIR/pixi-settings"
printf '[OK] Gestor de Ajustes instalado en %s/pixi-settings\n' "$INSTALL_DIR" | tee -a "$LOG"