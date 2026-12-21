# ==========================================
# Makefile Maestro - CustomKernel_Lavender
# ==========================================

TARGET ?= lavender_sdm660
-include targets/$(TARGET).mk

RUST_TARGET ?= aarch64-unknown-none
QEMU_MACHINE ?= virt
QEMU_CPU ?= cortex-a57
QEMU_KERNEL ?= build/kernel.bin
BOARD_PROFILE ?= virt

export TARGET RUST_TARGET BOARD_PROFILE

.PHONY: all check build build-lavender clean run run-elf

all: build

check:
	@bash scripts/check_env.sh

build:
	@bash scripts/build.sh

build-lavender:
	@$(MAKE) BOARD_PROFILE=lavender build

clean:
	@bash scripts/clean.sh

run: build
	@qemu-system-aarch64 -M $(QEMU_MACHINE) -cpu $(QEMU_CPU) -nographic -kernel $(QEMU_KERNEL)

run-elf: build
	@qemu-system-aarch64 -M $(QEMU_MACHINE) -cpu $(QEMU_CPU) -nographic -kernel build/kernel.elf
