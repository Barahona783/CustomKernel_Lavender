# ==========================================
# Makefile Maestro - CustomKernel_Lavender
# ==========================================

TARGET ?= lavender_sdm660
-include targets/$(TARGET).mk

.PHONY: all check build clean audit run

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
	@qemu-system-aarch64 -M virt -cpu cortex-a53 -nographic -kernel build/kernel.elf
