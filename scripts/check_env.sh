#!/usr/bin/env bash
set -euo pipefail

echo "[*] Verificando herramientas de desarrollo ARM64 para CustomKernel_Lavender..."

RUST_TARGET="${RUST_TARGET:-aarch64-unknown-none}"
BOARD_PROFILE="${BOARD_PROFILE:-virt}"

case "$BOARD_PROFILE" in
    virt | lavender)
        echo "[✔] Perfil de placa válido: $BOARD_PROFILE"
        ;;
    *)
        echo "[✘] BOARD_PROFILE inválido: $BOARD_PROFILE (use virt o lavender)."
        exit 1
        ;;
esac

is_aarch64_tool() {
    local cmd="$1"
    if [ -z "$cmd" ] || ! command -v "$cmd" >/dev/null 2>&1; then
        return 1
    fi
    case "$cmd" in
        *aarch64* | *arm64*)
            return 0
            ;;
    esac
    if "$cmd" -dumpmachine >/dev/null 2>&1; then
        local machine
        machine="$("$cmd" -dumpmachine 2>/dev/null || true)"
        case "$machine" in
            aarch64* | arm64*)
                return 0
                ;;
        esac
    fi
    return 1
}

pick_aarch64_tool() {
    local primary="$1"
    local fallback="$2"
    if is_aarch64_tool "$primary"; then
        echo "$primary"
    elif is_aarch64_tool "$fallback"; then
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

check_rust_src() {
    if ! command -v rustc >/dev/null 2>&1; then
        return 1
    fi
    local sysroot
    sysroot="$(rustc --print sysroot 2>/dev/null || true)"
    if [ -n "$sysroot" ] && [ -d "$sysroot/lib/rustlib/src/rust/library/core" ]; then
        echo "[✔] Fuentes de Rust (rust-src / core) encontradas en: $sysroot/lib/rustlib/src/rust/library/core"
        return 0
    fi
    echo "[!] No se encontraron las fuentes de 'core' en rust-src (necesarias si se compila con -Z build-std=core)."
    return 0
}

CC_TOOL="$(pick_aarch64_tool "${CC:-aarch64-linux-gnu-gcc}" "aarch64-none-elf-gcc")"
CXX_TOOL="$(pick_aarch64_tool "${CXX:-aarch64-linux-gnu-g++}" "aarch64-none-elf-g++")"
LD_TOOL="$(pick_aarch64_tool "${LD:-aarch64-linux-gnu-ld}" "aarch64-none-elf-ld")"
OBJCOPY_TOOL="$(pick_aarch64_tool "${OBJCOPY:-aarch64-linux-gnu-objcopy}" "aarch64-none-elf-objcopy")"
QEMU_TOOL="$(command -v qemu-system-aarch64 || true)"

STATUS=0
check_cmd "rustc" "rustc" "yes" || STATUS=1
check_cmd "cargo" "cargo" "yes" || STATUS=1
check_cmd "compilador C ARM64" "$CC_TOOL" "yes" || STATUS=1
check_cmd "compilador C++ ARM64" "$CXX_TOOL" "yes" || STATUS=1
check_cmd "enlazador ld ARM64" "$LD_TOOL" "yes" || STATUS=1
check_cmd "objcopy ARM64" "$OBJCOPY_TOOL" "yes" || STATUS=1
check_cmd "qemu-system-aarch64" "$QEMU_TOOL" "no"
check_rust_src || true

if command -v rustc >/dev/null 2>&1; then
    case "$RUST_TARGET" in
        aarch64-* | arm64_32-*)
            if rustc --print target-list | grep -qx "$RUST_TARGET"; then
                echo "[✔] Target de Rust ARM64 válido: $RUST_TARGET"
            else
                echo "[✘] Target de Rust no soportado por rustc: $RUST_TARGET"
                STATUS=1
            fi
            ;;
        *)
            echo "[✘] RUST_TARGET no es ARM64: $RUST_TARGET"
            STATUS=1
            ;;
    esac
fi

if [ "$STATUS" -ne 0 ]; then
    echo "[!] Faltan dependencias o validaciones obligatorias para compilar el kernel ARM64."
    exit 1
fi

echo "[✔] Entorno ARM64 verificado y listo para compilar."
