# Política de Seguridad - CustomKernel_Lavender

## Alcance y entorno de ejecución
`CustomKernel_Lavender` es un núcleo experimental escrito en Rust (`no_std`), C++ (*freestanding*) y ensamblador ARM64.

- **Consola del `init` (`rootfs/bin/init`)**: Está destinada exclusivamente a entornos de desarrollo y depuración en QEMU. La shell interactiva `/bin/sh` está **deshabilitada por defecto** y solo se activa explícitamente mediante `LAVENDER_SHELL=1` o el parámetro `lavender.shell=1` en `/proc/cmdline`.
- **Artefactos externos**: Los scripts `setup_kernel.sh` y `setup_shell.sh` exigen verificación de integridad mediante hash SHA-256 antes de extraer o instalar archivos.

## Reporte de vulnerabilidades
Si encuentras una vulnerabilidad de seguridad en este repositorio:

1. **No abras un issue público** con detalles explotables.
2. Envía un reporte privado a través de la pestaña **Security -> Advisories** del repositorio (o contacta directamente al mantenedor del proyecto).
3. Incluye: archivo/línea afectada, pasos para reproducir, impacto estimado y, si es posible, una propuesta de corrección.

## Proceso de respuesta y gestión de CVE
- **Confirmación inicial**: se revisará el reporte lo antes posible.
- **Evaluación y remediación**: los fallos de severidad alta o crítica en scripts de instalación, arranque o código del núcleo tendrán prioridad antes de liberar cambios.
- **Seguimiento**: cada corrección debe quedar registrada con evidencia de prueba (commit/PR y validación local o en CI).
