# ==========================================
# Makefile Maestro - CustomKernel_Lavender
# ==========================================

TARGET ?= lavender_sdm660
-include targets/$(TARGET).mk

RUST_TARGET ?= aarch64-alpine-linux-musl
QEMU_MACHINE ?= virt
QEMU_CPU ?= cortex-a57
QEMU_KERNEL ?= build/kernel.bin

export TARGET RUST_TARGET

.PHONY: all check build clean audit run run-elf

all: build

check:
	@bash scripts/check_env.sh

build:
	@bash scripts/build.sh

clean:
	@bash scripts/clean.sh

audit:
	@bash scripts/audit.sh

run: build
	@qemu-system-aarch64 -M $(QEMU_MACHINE) -cpu $(QEMU_CPU) -nographic -kernel $(QEMU_KERNEL)

run-elf: build
	@qemu-system-aarch64 -M $(QEMU_MACHINE) -cpu $(QEMU_CPU) -nographic -kernel build/kernel.elf
