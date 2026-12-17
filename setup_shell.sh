#!/bin/bash
# ==========================================
# Instalador de Shell (BusyBox ARM64) - Lavender
# ==========================================

set -euo pipefail

PROJECT_DIR="${PWD}"
ROOTFS_BIN="$PROJECT_DIR/rootfs/bin"
# Define BUSYBOX_URL con una URL válida o ruta local (ej. file:///ruta/al/binario)
BUSYBOX_URL="${BUSYBOX_URL:-}"
# Define BUSYBOX_SHA256 (64 caracteres hex) para exigir verificación antes de instalar
BUSYBOX_SHA256="${BUSYBOX_SHA256:-}"
CACHE_BIN="$PROJECT_DIR/.lavender_busybox_aarch64.bin"

echo "[*] Asegurando la existencia de la carpeta $ROOTFS_BIN..."
for cmd in curl sha256sum; do
    if ! command -v "$cmd" &> /dev/null; then
        echo "[!] Error: La herramienta '$cmd' es requerida pero no está instalada."
        exit 1
    fi
done

if [ -z "$BUSYBOX_URL" ]; then
    echo "[!] Error: BUSYBOX_URL no está definida."
    echo "[!] Proporciona una URL válida o ruta local (ej. BUSYBOX_URL=\"file:///ruta/al/binario\")."
    exit 1
fi

EXPECTED_SHA256=""
if [ -n "$BUSYBOX_SHA256" ]; then
    EXPECTED_SHA256="$(printf '%s' "$BUSYBOX_SHA256" | tr '[:upper:]' '[:lower:]')"
    if ! [[ "$EXPECTED_SHA256" =~ ^[0-9a-f]{64}$ ]]; then
        echo "[!] Error: BUSYBOX_SHA256 debe ser un hash SHA-256 válido de 64 caracteres hexadecimales."
        exit 1
    fi
fi

mkdir -p "$ROOTFS_BIN"

if [ -f "$CACHE_BIN" ] && [ -n "$EXPECTED_SHA256" ]; then
    EXISTING_SHA256="$(sha256sum "$CACHE_BIN" | awk '{print $1}')"
    if [ "$EXISTING_SHA256" != "$EXPECTED_SHA256" ]; then
        echo "[!] La caché existente no coincide con BUSYBOX_SHA256; se descargará/copiará de nuevo."
        rm -f "$CACHE_BIN"
    fi
fi

if [ -f "$CACHE_BIN" ]; then
    echo "[*] Reanudando/usando caché existente: $CACHE_BIN"
else
    echo "[*] Obteniendo binario para ARM64 desde: $BUSYBOX_URL"
fi

curl -fL -C - --retry 3 --retry-delay 2 -o "$CACHE_BIN" "$BUSYBOX_URL"

ACTUAL_SHA256="$(sha256sum "$CACHE_BIN" | awk '{print $1}')"
echo "[*] SHA-256 obtenido: $ACTUAL_SHA256"

if [ -n "$EXPECTED_SHA256" ]; then
    if [ "$ACTUAL_SHA256" != "$EXPECTED_SHA256" ]; then
        echo "[!] Error: El SHA-256 no coincide con el esperado ($EXPECTED_SHA256)."
        echo "[!] No se instalará en $ROOTFS_BIN/sh. Si la caché está corrupta, bórrala con: rm -f \"$CACHE_BIN\""
        exit 1
    fi
    echo "[✔] Integridad SHA-256 verificada correctamente."
else
    echo "[!] Aviso: BUSYBOX_SHA256 no definido; se recomienda fijar el hash SHA-256 del binario."
fi

cp "$CACHE_BIN" "$ROOTFS_BIN/sh"
chmod +x "$ROOTFS_BIN/sh"
rm -f "$CACHE_BIN"

echo "[✔] ¡Listo! El entorno de usuario ya cuenta con su binario en $ROOTFS_BIN/sh."
