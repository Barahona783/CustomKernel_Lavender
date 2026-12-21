# CustomKernel_Lavender

Kernel experimental propio para ARM64, desarrollado desde cero con **Rust `no_std`**, **C++ freestanding** y ensamblador ARM64. El proyecto no incorpora ni compila el kernel de LineageOS/Android.

## Estructura

| Ruta | Contenido |
|---|---|
| `arch/arm64/` | Código de arranque, vectores de excepción y linker script |
| `kernel/` | Núcleo Rust: memoria, MMU, temporizador, GIC y salida serial |
| `hal_cpp/` | Componentes freestanding en C++ |
| `targets/` | Perfil del dispositivo Lavender / Snapdragon 660 |
| `scripts/` | Comprobación del entorno, compilación y limpieza |
| `Makefile` | Punto de entrada para las tareas habituales |
| `CONTRIBUTING.md` | Guía para preparar el entorno y comenzar cambios |
| `SECURITY-REVIEW.md` | Informe de revisión y riesgos de validación |

## Comandos

```bash
make check   # Comprueba las herramientas disponibles
make build   # Compila el kernel propio en build/
make build-lavender # Compila el perfil board-lavender
make run     # Ejecuta el kernel en QEMU ARM64
make clean   # Elimina artefactos generados
```

`make run` usa la máquina virtual `virt` de QEMU por defecto. El perfil Lavender describe el dispositivo objetivo; el arranque en hardware real todavía requiere adaptación y validación específicas.
