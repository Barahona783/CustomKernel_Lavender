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

Empieza leyendo `README.md`, `Makefile`, `arch/arm64/boot.S`, `arch/arm64/linker.ld` y `kernel/src/main.rs`. El objetivo predeterminado de QEMU es `virt`/`cortex-a57`; el perfil Lavender no significa que el arranque en el teléfono ya esté soportado.

## 2. Prepara las herramientas

Se necesitan `make`, Rust (`rustc` y `cargo`) y un toolchain cruzado ARM64 compatible con el proyecto:

- `aarch64-linux-gnu-gcc`
- `aarch64-linux-gnu-g++`
- `aarch64-linux-gnu-ld`
- `aarch64-linux-gnu-objcopy`

QEMU (`qemu-system-aarch64`) es necesario para ejecutar el kernel, pero es opcional para revisar el entorno.
El Makefile configura `RUST_TARGET=aarch64-alpine-linux-musl` por defecto; verifica que el target Rust esté disponible y sea compatible con el kernel antes de compilar.

> **Limitación actual:** `make check` solo comprueba que encuentra ejecutables y puede aceptar `gcc`, `g++`, `ld` y `objcopy` nativos del host. No verifica su arquitectura. Confirma que el toolchain sea ARM64 antes de confiar en el resultado; la revisión de seguridad documenta esta brecha.

## 3. Usa el flujo de desarrollo

```bash
make check
make build
make run
```

`make build` genera `build/kernel.elf` y `build/kernel.bin`. `make run` inicia el binario en QEMU. Si el entorno no tiene toolchain ARM64, la compilación puede fallar aunque `make check` indique que las herramientas están presentes. No marques un build como válido hasta verificar que el ELF resultante es AArch64.

Para borrar únicamente artefactos de compilación:

```bash
make clean
```

## 4. Haz cambios pequeños y verificables

1. Crea una rama para una tarea concreta.
2. Identifica el componente responsable antes de editar; mantén el ensamblador de arranque, Rust y C++ en sus capas correspondientes.
3. En Rust, conserva el modelo `no_std` y limita el código `unsafe`; documenta las invariantes cuando sea necesario.
4. No añadas binarios descargados ni dependencias externas sin fijar versión y verificar su procedencia e integridad.
5. Ejecuta las comprobaciones pertinentes, revisa `git diff` y explica claramente cualquier validación que no haya podido ejecutarse.
6. Abre un pull request pequeño que describa propósito, cambios, pruebas y limitaciones.

## 5. Seguridad y límites

El kernel es experimental. No lo instales en hardware ni lo uses para proteger datos hasta contar con validación específica del dispositivo, arranque, memoria, interrupciones y recuperación. No incluyas claves, credenciales ni datos personales en el repositorio. Reporta las vulnerabilidades de forma privada al mantenedor, no en un issue público con detalles explotables.
