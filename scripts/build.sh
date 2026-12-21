#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BUILD_DIR="$ROOT_DIR/build"
ARCH_DIR="$ROOT_DIR/arch/arm64"
KERNEL_DIR="$ROOT_DIR/kernel"
CPP_DIR="$ROOT_DIR/hal_cpp"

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

CC="$(pick_aarch64_tool "${CC:-aarch64-linux-gnu-gcc}" "aarch64-none-elf-gcc")"
CXX="$(pick_aarch64_tool "${CXX:-aarch64-linux-gnu-g++}" "aarch64-none-elf-g++")"
LD="$(pick_aarch64_tool "${LD:-aarch64-linux-gnu-ld}" "aarch64-none-elf-ld")"
OBJCOPY="$(pick_aarch64_tool "${OBJCOPY:-aarch64-linux-gnu-objcopy}" "aarch64-none-elf-objcopy")"

if [ -z "$CC" ] || [ -z "$CXX" ] || [ -z "$LD" ] || [ -z "$OBJCOPY" ]; then
    echo "[✘] Faltan herramientas de compilación o enlace ARM64 (CC/CXX/LD/OBJCOPY)."
    exit 1
fi

TARGET_TRIPLE="${RUST_TARGET:-aarch64-unknown-none}"
BOARD_PROFILE="${BOARD_PROFILE:-virt}"
case "$TARGET_TRIPLE" in
    aarch64-* | arm64_32-*)
        ;;
    *)
        echo "[✘] TARGET_TRIPLE inválido para ARM64: $TARGET_TRIPLE"
        exit 1
        ;;
esac

case "$BOARD_PROFILE" in
virt)
    BOARD_FEATURES=()
    ;;
lavender)
    BOARD_FEATURES=(--features board-lavender)
    ;;
*)
    echo "[✘] BOARD_PROFILE inválido: $BOARD_PROFILE (use virt o lavender)."
    exit 1
    ;;
esac

if ! rustc --print target-list | grep -qx "$TARGET_TRIPLE"; then
    echo "[✘] El target de Rust '$TARGET_TRIPLE' no está disponible en rustc."
    exit 1
fi

mkdir -p "$BUILD_DIR"

echo "[*] Compilando arranque ARM64 (boot.S) usando $CC..."
"$CC" -ffreestanding -c "$ARCH_DIR/boot.S" -o "$BUILD_DIR/boot.o"

echo "[*] Compilando vectores ARM64 (vectors.S) usando $CC..."
"$CC" -ffreestanding -c "$ARCH_DIR/vectors.S" -o "$BUILD_DIR/vectors.o"

echo "[*] Compilando capa C++ freestanding (device_info.cpp) usando $CXX..."
"$CXX" -ffreestanding -fno-exceptions -fno-rtti -fno-use-cxa-atexit \
    -Wall -Wextra -I"$CPP_DIR/include" \
    -c "$CPP_DIR/src/device_info.cpp" -o "$BUILD_DIR/device_info.o"

echo "[*] Compilando núcleo Rust usando target: $TARGET_TRIPLE..."
RUSTC_BOOTSTRAP=1 cargo rustc --manifest-path "$KERNEL_DIR/Cargo.toml" \
    -Z build-std=core \
    --target "$TARGET_TRIPLE" \
    --release \
    --lib \
    --crate-type staticlib \
    "${BOARD_FEATURES[@]}" \
    -- -C link-arg=-nostdlib

REL_DIR="$KERNEL_DIR/target/$TARGET_TRIPLE/release"
RUST_INPUT="$REL_DIR/liblavender_kernel.a"

if [ ! -f "$RUST_INPUT" ]; then
    FOUND_A="$(find "$REL_DIR" -maxdepth 1 -name '*.a' | head -n 1 || true)"
    if [ -n "$FOUND_A" ]; then
        RUST_INPUT="$FOUND_A"
    else
        echo "[✘] No se encontró ningún archivo estático (.a) en $REL_DIR para el target $TARGET_TRIPLE."
        exit 1
    fi
fi

echo "[*] Enlazando binario del kernel usando $LD..."
"$LD" -T "$ARCH_DIR/linker.ld" -nostdlib \
    "$BUILD_DIR/boot.o" \
    "$BUILD_DIR/vectors.o" \
    "$BUILD_DIR/device_info.o" \
    "$RUST_INPUT" \
    -o "$BUILD_DIR/kernel.elf"

if command -v readelf >/dev/null 2>&1; then
    if ! readelf -h "$BUILD_DIR/kernel.elf" | grep -q "AArch64"; then
        echo "[✘] El ELF generado no tiene arquitectura AArch64."
        exit 1
    fi
elif command -v file >/dev/null 2>&1; then
    if ! file "$BUILD_DIR/kernel.elf" | grep -qiE "aarch64|arm aarch64"; then
        echo "[✘] El ELF generado no tiene arquitectura AArch64."
        exit 1
    fi
fi

"$OBJCOPY" -O binary "$BUILD_DIR/kernel.elf" "$BUILD_DIR/kernel.bin"

echo "[✔] Compilación ARM64 verificada en: $BUILD_DIR/kernel.elf y $BUILD_DIR/kernel.bin"
