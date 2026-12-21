# Perfil objetivo: Redmi Note 7 (lavender), ARM64 / SDM660
TARGET_NAME      ?= lavender
TARGET_ARCH      ?= arm64
TARGET_SUBARCH   ?= arm64
TARGET_PLATFORM  ?= sdm660
TARGET_CPU_CORES ?= 8

# El target usa QEMU virt como plataforma de prueba; seleccione lavender
# explícitamente con `make build-lavender` para compilar el perfil del dispositivo.
RUST_TARGET      ?= aarch64-unknown-none
KERNEL_LOAD_ADDR ?= 0x40080000
QEMU_MACHINE     ?= virt
QEMU_CPU         ?= cortex-a53
QEMU_KERNEL      ?= build/kernel.bin
