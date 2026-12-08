#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

echo "[*] Limpiando artefactos de compilación en $ROOT_DIR..."

rm -rf "$ROOT_DIR/build"
rm -rf "$ROOT_DIR/kernel/target"

find "$ROOT_DIR" -type f \( -name "*.o" -o -name "*.elf" -o -name "*.bin" \) -delete

echo "[✔] Limpieza completada."
