# Revisión de seguridad y gobernanza

**Proyecto:** CustomKernel_Lavender
**Fecha de revisión:** 2026-12-16
**Estado:** evaluación inicial; los hallazgos no se han corregido.

## Resumen

La revisión identificó tres riesgos de severidad alta: una shell root sin autenticación en el init del rootfs y dos descargas de componentes externos que se instalan sin verificar su integridad. La exposición real de la shell depende de dónde y cómo se ejecute el kernel; confirmar si se limita a una consola de desarrollo es una prioridad.

## Hallazgos

| # | Severidad | Archivo y líneas | Hallazgo | Confianza |
|---|---|---|---|---|
| 1 | Alta | `rootfs/bin/init:17` | El init ejecuta `/bin/sh` directamente. Quien tenga acceso a la consola del sistema obtiene una shell root sin autenticación. `make run` expone la consola de QEMU; no se pudo determinar si el mismo init se usa en hardware accesible a terceros. | 9/10 |
| 2 | Alta | `setup_kernel.sh:37` | Descarga el código fuente desde la rama móvil `lineage-19.1` y lo descomprime sin fijar un commit ni verificar checksum o firma. El contenido puede cambiar sin que el proyecto lo detecte. | 9/10 |
| 3 | Alta | `setup_shell.sh.:15` | Descarga el binario BusyBox ARM64 desde busybox.net y lo instala como `/bin/sh` sin validar checksum o firma. El nombre del archivo en el repositorio incluye literalmente un punto final (`setup_shell.sh.`). | 9/10 |

### Acciones recomendadas

1. Determinar y documentar si el init está destinado exclusivamente a QEMU/desarrollo. Si la consola puede estar disponible en un dispositivo desplegado, sustituir la shell automática por un mecanismo de acceso autenticado y limitar el acceso de depuración.
2. Fijar la fuente del kernel a una revisión inmutable y verificar su integridad antes de extraerla.
3. Fijar y verificar criptográficamente el artefacto BusyBox antes de copiarlo al rootfs; preferir una compilación reproducible o un artefacto firmado.

## Gobernanza y controles observados

### Presentes en el repositorio

- `README.md` describe el proyecto, su estructura y los comandos principales.
- `Makefile` ofrece objetivos para comprobar herramientas, compilar, ejecutar, limpiar y auditar.
- `scripts/check_env.sh` comprueba herramientas del entorno; `scripts/build.sh` compila el proyecto.
- `scripts/audit.sh` guarda un inventario local de procesos y sockets. No es un análisis de vulnerabilidades ni de dependencias.
- `kernel/Cargo.lock` está presente; actualmente solo registra el paquete `lavender_kernel`, sin dependencias externas.
- `.gitignore` excluye artefactos de compilación y algunos nombres habituales de claves y credenciales.

### No encontrados entre los archivos versionados

- Política de divulgación o respuesta a vulnerabilidades (`SECURITY.md`).
- Guía de contribución (`CONTRIBUTING.md`).
- Asignación de responsables de código (`.github/CODEOWNERS`).
- Actualizaciones automatizadas de dependencias (Dependabot).
- Workflows de CI para compilación, análisis estático o escaneo de dependencias.
- Proceso documentado de gestión de CVE, revisión de cambios o respuesta a incidentes.

La ausencia de estos archivos en el repositorio no demuestra que no existan controles configurados en GitHub u otros sistemas. No se verificaron protecciones de ramas, permisos del repositorio ni ajustes de la organización.

## Alcance y seguimiento

Esta evaluación es una revisión inicial del contenido versionado y de los flujos de descarga identificados; no es una auditoría formal, prueba de penetración ni certificación. Antes de cerrar los hallazgos, validar el modo de despliegue de la consola y probar las verificaciones de integridad propuestas. Registrar responsable, fecha objetivo y evidencia de remediación al abordar cada hallazgo.
