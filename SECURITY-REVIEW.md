# Informe de revisión de seguridad

**Proyecto:** CustomKernel_Lavender
**Fecha:** 2026-12-17
**Tipo:** revisión estática inicial; no es una auditoría formal ni una prueba de penetración.

## Resumen ejecutivo

En la revisión del código actualmente conservado no se confirmó una vulnerabilidad explotable. Los tres problemas descritos en revisiones anteriores ya no están en el árbol: se retiraron el `rootfs` con shell root y los scripts que descargaban el kernel LineageOS y BusyBox.

Sí queda una brecha de validación: `make check` verifica que haya herramientas con determinados nombres, pero no confirma que sean compiladores ARM64. El build puede seleccionar herramientas nativas del host y fallar al ensamblar código ARM64. Por ello, que `make check` termine correctamente no demuestra que el kernel se compiló ni validó para ARM64.

## Hallazgos

| # | Severity | File | Lines | Vulnerability | Confidence |
|---|----------|------|-------|---------------|------------|
| 1 | 🟡 MEDIUM | `scripts/check_env.sh`; `scripts/build.sh` | 37-50; 22-25, 39-48 | Brecha de validación, no vulnerabilidad explotable confirmada: se aceptan herramientas del host y no se valida la arquitectura del compilador, del target Rust ni del artefacto. | 9/10 |

### Impacto y recomendación

Una verificación positiva puede dar falsa confianza, mientras que el build usa el ensamblador equivocado o produce un artefacto no válido para el objetivo. Exigir herramientas cruzadas ARM64, comprobar sus targets y validar la arquitectura del ELF antes de marcar la compilación como correcta. Hasta entonces, no tratar `make check` como prueba de que el binario es ARM64.

## Hallazgos anteriores retirados

- **Shell root sin autenticación:** el directorio `rootfs/` ya no forma parte del proyecto.
- **Descarga mutable de LineageOS:** se retiró `setup_kernel.sh` y el build alternativo que lo usaba.
- **Descarga no verificada de BusyBox:** se retiraron ambos scripts `setup_shell.sh` y `setup_shell.sh.`.

## Alcance y límites

Se revisaron estáticamente el arranque y linker ARM64, vectores, núcleo Rust, HAL C++, Makefile, scripts de compilación/verificación/limpieza y perfil Lavender. No se ejecutó el kernel en QEMU ni en hardware; QEMU no está instalado en el entorno de revisión. Tampoco hay pruebas automatizadas o CI en el árbol actual. La ausencia de hallazgos confirmados no constituye garantía de seguridad.
