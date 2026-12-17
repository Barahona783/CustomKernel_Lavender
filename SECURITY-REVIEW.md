# Informe de revisión de seguridad

**Proyecto:** CustomKernel_Lavender
**Fecha:** 2026-12-17
**Tipo:** revisión estática inicial; no es una auditoría formal ni una prueba de penetración.

## Resumen ejecutivo

En la revisión del código actualmente conservado no se confirmó una vulnerabilidad explotable. Los tres problemas descritos en revisiones anteriores ya no están en el árbol: se retiraron el `rootfs` con shell root y los scripts que descargaban el kernel LineageOS y BusyBox.

`scripts/build.sh` ya valida herramientas ARM64 (`is_aarch64_tool` / `pick_aarch64_tool`), comprueba que el target Rust (`aarch64-unknown-none`) esté disponible, compila `core` con `RUSTC_BOOTSTRAP=1` y `-Z build-std=core`, y verifica que el ELF resultante (`build/kernel.elf`) corresponda a `AArch64` antes de generar `build/kernel.bin`. Sin embargo, `scripts/check_env.sh` (`make check`) aún puede presentar una brecha de validación si no verifica explícitamente la arquitectura/target de las herramientas detectadas. Por ello, que `make check` termine correctamente no sustituye la verificación del target ARM64 ni del ELF generado.

## Hallazgos

| # | Severity | File | Lines | Vulnerability | Confidence |
|---|----------|------|-------|---------------|------------|
| 1 | 🟡 MEDIUM | `scripts/check_env.sh` | 37-50 | Brecha de validación, no vulnerabilidad explotable confirmada: `make check` puede limitarse a comprobar presencia de ejecutables sin exigir/confirmar su arquitectura ARM64 (a diferencia de `scripts/build.sh`, que ya valida herramientas ARM64, target Rust y ELF `AArch64`). | 8/10 |

### Impacto y recomendación

Una verificación positiva en `make check` puede dar falsa confianza si no confirma la arquitectura cruzada de las herramientas. Mantener la exigencia de herramientas cruzadas ARM64, la comprobación del target Rust y la validación de `AArch64` sobre el ELF antes de marcar un build como válido, y alinear `scripts/check_env.sh` con esos mismos criterios.

## Hallazgos anteriores retirados

- **Shell root sin autenticación:** el directorio `rootfs/` ya no forma parte del proyecto.
- **Descarga mutable de LineageOS:** se retiró `setup_kernel.sh` y el build alternativo que lo usaba.
- **Descarga no verificada de BusyBox:** se retiraron los scripts `setup_shell.sh` asociados a esa descarga.

## Alcance y límites

Se revisaron estáticamente el arranque y linker ARM64, vectores, núcleo Rust, HAL C++, `Makefile`, scripts de compilación/verificación/limpieza y perfil Lavender. La compilación cruzada ARM64 (`make build`) generó `build/kernel.elf` y `build/kernel.bin` con `aarch64-unknown-none`. La ejecución en QEMU (`make run`) o en hardware real queda fuera de esta revisión estática y requiere validación adicional. Tampoco hay pruebas automatizadas o CI en el árbol actual. La ausencia de hallazgos confirmados no constituye garantía de seguridad.
