#!/bin/bash
# ==========================================
# Script de Configuración y Descarga - Lavender
# ==========================================

set -euo pipefail

PROJECT_DIR="${PWD}"
KERNEL_SRC="$PROJECT_DIR/kernel-source"
KERNEL_REPO="LineageOS/android_kernel_xiaomi_sdm660"
KERNEL_REF="${KERNEL_REF:-lineage-19.1}"
KERNEL_SHA256="${KERNEL_SHA256:-7009f444907cd2b6366011f75aac2b7ee9e9d1e5796a5d566bb924e00a2098ef}"
CACHE_ZIP="$PROJECT_DIR/.lavender_kernel_${KERNEL_REF//\//_}.zip"

echo "[*] Preparando el entorno para el código fuente en: $KERNEL_SRC"

for cmd in curl unzip sha256sum; do
    if ! command -v "$cmd" &> /dev/null; then
        echo "[!] Error: La herramienta '$cmd' es requerida pero no está instalada."
        exit 1
    fi
done

EXPECTED_SHA256="$(printf '%s' "$KERNEL_SHA256" | tr '[:upper:]' '[:lower:]')"
if ! [[ "$EXPECTED_SHA256" =~ ^[0-9a-f]{64}$ ]]; then
    echo "[!] Error: KERNEL_SHA256 debe ser un hash SHA-256 válido de 64 caracteres hexadecimales."
    exit 1
fi

mkdir -p "$KERNEL_SRC"

if [ -n "$(ls -A "$KERNEL_SRC" 2>/dev/null)" ]; then
    echo "[!] Nota: La carpeta 'kernel-source' ya contiene archivos."
    read -r -p "¿Deseas sobreescribir y descargar de nuevo? (s/N): " choice
    case "$choice" in
        s|S)
            echo "[*] Limpiando contenido anterior..."
            rm -rf "${KERNEL_SRC:?}"/* "${KERNEL_SRC:?}"/.[!.]* 2>/dev/null || true
            ;;
        *)
            echo "[*] Omitiendo descarga. Conservando archivos actuales."
            exit 0
            ;;
    esac
fi

ZIP_URL="https://github.com/${KERNEL_REPO}/archive/${KERNEL_REF}.zip"

if [ -f "$CACHE_ZIP" ]; then
    EXISTING_SHA256="$(sha256sum "$CACHE_ZIP" | awk '{print $1}')"
    if [ "$EXISTING_SHA256" != "$EXPECTED_SHA256" ]; then
        echo "[!] La caché existente no coincide con el SHA-256 esperado; se descargará de nuevo."
        rm -f "$CACHE_ZIP"
    else
        echo "[*] Caché válida encontrada: $CACHE_ZIP"
    fi
fi

if [ ! -f "$CACHE_ZIP" ]; then
    echo "[*] Descargando código fuente ($KERNEL_REPO @ $KERNEL_REF)..."
    curl -fL --retry 3 --retry-delay 2 -o "$CACHE_ZIP" "$ZIP_URL"
fi

ACTUAL_SHA256="$(sha256sum "$CACHE_ZIP" | awk '{print $1}')"
echo "[*] SHA-256 verificado: $ACTUAL_SHA256"

if [ "$ACTUAL_SHA256" != "$EXPECTED_SHA256" ]; then
    echo "[!] Error: El SHA-256 no coincide con el esperado ($EXPECTED_SHA256)."
    rm -f "$CACHE_ZIP"
    exit 1
fi
echo "[✔] Integridad SHA-256 verificada correctamente."

(
    cd "$KERNEL_SRC"
    echo "[*] Descomprimiendo archivos..."
    unzip -q "$CACHE_ZIP"

    EXTRACTED_DIR="$(find . -maxdepth 1 -type d -name "android_kernel_xiaomi_sdm660-*" | head -n 1)"
    if [ -z "$EXTRACTED_DIR" ]; then
        echo "[!] Error: No se encontró el directorio extraído del código fuente."
        exit 1
    fi

    echo "[*] Organizando la estructura del proyecto..."
    shopt -s dotglob nullglob
    mv "$EXTRACTED_DIR"/* .
    shopt -u dotglob nullglob
    rmdir "$EXTRACTED_DIR"
)

rm -f "$CACHE_ZIP"

echo "[✔] ¡Listo! El código fuente del kernel se ha configurado correctamente en: $KERNEL_SRC"
