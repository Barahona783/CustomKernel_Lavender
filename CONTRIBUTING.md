# Guía para empezar a trabajar

Esta guía es el punto de entrada para contribuir al kernel propio de Lavender. El proyecto está escrito en Rust `no_std`, C++ freestanding y ensamblador ARM64; no incluye el kernel de LineageOS/Android.

## 1. Conoce el árbol

| Ruta | Responsabilidad |
|---|---|
| `arch/arm64/` | Arranque, vectores de excepción y linker script |
| `kernel/src/` | Núcleo Rust: inicialización, memoria, MMU, GIC, temporizador y serial |
| `hal_cpp/` | Componentes C++ freestanding |
| `targets/` | Perfil del dispositivo Lavender / Snapdragon 660 |
| `scripts/` | Comprobación del entorno, compilación y limpieza |
| `Makefile` | Comandos de desarrollo |

Empieza leyendo `README.md`, `Makefile`, `arch/arm64/boot.S`, `arch/arm64/linker.ld` y `kernel/src/main.rs`. El objetivo predeterminado de QEMU es `virt`/`cortex-a57`[span_0](start_span)[span_0](end_span); el perfil Lavender no significa que el arranque en el teléfono ya esté soportado.

## 2. Prepara las herramientas

Se necesitan `make`, Rust (`rustc`, `cargo` y `rust-src`)[span_1](start_span)[span_1](end_span) y un toolchain cruzado ARM64 compatible con el proyecto[span_2](start_span)[span_2](end_span):

- `aarch64-linux-gnu-gcc`[span_3](start_span)[span_3](end_span)
- `aarch64-linux-gnu-g++`[span_4](start_span)[span_4](end_span)
- `aarch64-linux-gnu-ld`[span_5](start_span)[span_5](end_span)
- `aarch64-linux-gnu-objcopy`[span_6](start_span)[span_6](end_span)

QEMU (`qemu-system-aarch64`) es necesario para ejecutar el kernel[span_7](start_span)[span_7](end_span), pero es opcional para revisar el entorno.
El `Makefile` configura `RUST_TARGET ?= aarch64-unknown-none` por defecto[span_8](start_span)[span_8](end_span) y `scripts/build.sh` compila `core` desde `rust-src` mediante `-Z build-std=core` con `RUSTC_BOOTSTRAP=1`[span_9](start_span)[span_9](end_span). Verifica que el target Rust esté disponible y sea compatible con el kernel antes de compilar[span_10](start_span)[span_10](end_span).

> **Limitación actual:** `make check` solo comprueba que encuentra ejecutables y puede aceptar `gcc`, `g++`, `ld` y `objcopy` nativos del host. No verifica su arquitectura. Confirma que el toolchain sea ARM64 antes de confiar en el resultado; la revisión de seguridad documenta esta brecha.

## 3. Usa el flujo de desarrollo

```bash
make check
make build
make run
