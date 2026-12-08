#!/usr/bin/env bash
set -euo pipefail

echo "[*] Verificando herramientas de desarrollo para CustomKernel_Lavender..."

pick_tool() {
    local primary="$1"
    local fallback="$2"
    if command -v "$primary" >/dev/null 2>&1; then
        echo "$primary"
    elif command -v "$fallback" >/dev/null 2>&1; then
        echo "$fallback"
    else
        echo ""
    fi
}

check_cmd() {
    local label="$1"
    local cmd="$2"
    local required="$3"

    if [ -n "$cmd" ] && command -v "$cmd" >/dev/null 2>&1; then
        echo "[✔] $label ($cmd) encontrado: $(command -v "$cmd")"
        return 0
    else
        if [ "$required" = "yes" ]; then
            echo "[✘] Falta herramienta requerida: $label"
            return 1
        else
            echo "[!] Herramienta opcional no encontrada: $label"
            return 0
        fi
    fi
}

CC_TOOL="$(pick_tool "${CC:-aarch64-linux-gnu-gcc}" "gcc")"
CXX_TOOL="$(pick_tool "${CXX:-aarch64-linux-gnu-g++}" "g++")"
LD_TOOL="$(pick_tool "${LD:-aarch64-linux-gnu-ld}" "ld")"
OBJCOPY_TOOL="$(pick_tool "${OBJCOPY:-aarch64-linux-gnu-objcopy}" "objcopy")"
QEMU_TOOL="$(command -v qemu-system-aarch64 || true)"

STATUS=0
check_cmd "rustc" "rustc" "yes" || STATUS=1
check_cmd "cargo" "cargo" "yes" || STATUS=1
check_cmd "compilador C" "$CC_TOOL" "yes" || STATUS=1
check_cmd "compilador C++" "$CXX_TOOL" "yes" || STATUS=1
check_cmd "enlazador ld" "$LD_TOOL" "yes" || STATUS=1
check_cmd "objcopy" "$OBJCOPY_TOOL" "yes" || STATUS=1
check_cmd "qemu-system-aarch64" "$QEMU_TOOL" "no"

if [ "$STATUS" -ne 0 ]; then
    echo "[!] Faltan dependencias obligatorias para compilar el kernel ARM64."
    exit 1
fi

echo "[✔] Entorno listo para compilar."
