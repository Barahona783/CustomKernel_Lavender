#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BUILD_DIR="$ROOT_DIR/build"
ARCH_DIR="$ROOT_DIR/arch/arm64"
KERNEL_DIR="$ROOT_DIR/kernel"
CPP_DIR="$ROOT_DIR/hal_cpp"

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

CC="$(pick_tool "${CC:-aarch64-linux-gnu-gcc}" "gcc")"
CXX="$(pick_tool "${CXX:-aarch64-linux-gnu-g++}" "g++")"
LD="$(pick_tool "${LD:-aarch64-linux-gnu-ld}" "ld")"
OBJCOPY="$(pick_tool "${OBJCOPY:-aarch64-linux-gnu-objcopy}" "objcopy")"

if [ -z "$CC" ] || [ -z "$CXX" ] || [ -z "$LD" ] || [ -z "$OBJCOPY" ]; then
    echo "[✘] Faltan herramientas de compilación o enlace (CC/CXX/LD/OBJCOPY)."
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

HOST_TARGET="$(rustc -vV | sed -n 's/^host: //p')"
TARGET_TRIPLE="${RUST_TARGET:-}"

if [ -z "$TARGET_TRIPLE" ]; then
    if rustc --print target-list | grep -qx "aarch64-unknown-none"; then
        TARGET_TRIPLE="aarch64-unknown-none"
    else
        TARGET_TRIPLE="$HOST_TARGET"
    fi
fi

echo "[*] Compilando núcleo Rust usando target: $TARGET_TRIPLE..."
cargo rustc --manifest-path "$KERNEL_DIR/Cargo.toml" \
    --target "$TARGET_TRIPLE" \
    --release \
    -- -C link-arg=-nostdlib

REL_DIR="$KERNEL_DIR/target/$TARGET_TRIPLE/release"
RUST_INPUT=""

if [ -f "$REL_DIR/liblavender_kernel.a" ]; then
    RUST_INPUT="$REL_DIR/liblavender_kernel.a"
else
    echo "[*] Generando objeto reubicable desde kernel/src/main.rs..."
    rustc --edition 2021 -O --crate-type staticlib \
        -C panic=abort \
        "$KERNEL_DIR/src/main.rs" \
        -o "$BUILD_DIR/liblavender_kernel.a" 2>/dev/null || \
    rustc --edition 2021 -O --emit=obj \
        "$KERNEL_DIR/src/main.rs" \
        -o "$BUILD_DIR/rust_kernel.o"

    if [ -f "$BUILD_DIR/liblavender_kernel.a" ]; then
        RUST_INPUT="$BUILD_DIR/liblavender_kernel.a"
    else
        RUST_INPUT="$BUILD_DIR/rust_kernel.o"
    fi
fi

echo "[*] Enlazando binario del kernel usando $LD..."
"$LD" -T "$ARCH_DIR/linker.ld" -nostdlib \
    "$BUILD_DIR/boot.o" \
    "$BUILD_DIR/vectors.o" \
    "$BUILD_DIR/device_info.o" \
    "$RUST_INPUT" \
    -o "$BUILD_DIR/kernel.elf"

"$OBJCOPY" -O binary "$BUILD_DIR/kernel.elf" "$BUILD_DIR/kernel.bin"

echo "[✔] Compilación lista en: $BUILD_DIR/kernel.elf y $BUILD_DIR/kernel.bin"
