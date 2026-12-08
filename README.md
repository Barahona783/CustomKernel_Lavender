# CustomKernel_Lavender

Núcleo experimental propio escrito desde cero en **Rust (`no_std`)**, **C++ (*freestanding*)** y **ensamblador ARM64**, diseñado para ser ligero, portable y libre de dependencias de Android.

## Estructura del Proyecto

- `arch/arm64/`: Arranque temprano (`boot.S`) y mapa de memoria (`linker.ld`).
- `kernel/`: Núcleo principal en Rust (`main.rs`, salida serial `serial.rs`, gestión de memoria `mm.rs`).
- `hal_cpp/`: Capa de abstracción y perfiles de hardware en C++ sin dependencias pesadas.
- `targets/`: Perfiles de hardware objetivo (por ejemplo `lavender_sdm660.mk`).
- `scripts/`: Automatización de verificación, compilación, limpieza y auditoría.

## Comandos Rápidos

```bash
make check   # Verifica herramientas instaladas (rustc, cargo, toolchain ARM64, QEMU)
make build   # Compila ensamblador, C++ y Rust y genera build/kernel.elf y build/kernel.bin
make run     # Compila y arranca el kernel en QEMU (ARM64)
make clean   # Limpia artefactos de compilación
make audit   # Ejecuta una auditoría local en build/audit.log
