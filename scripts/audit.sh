#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BUILD_DIR="$ROOT_DIR/build"
AUDIT_LOG="$BUILD_DIR/audit.log"

mkdir -p "$BUILD_DIR"

{
    echo "=================================================="
    echo "Auditoría local - CustomKernel_Lavender"
    echo "Fecha: $(date)"
    echo "Directorio: $ROOT_DIR"
    echo "=================================================="

    if command -v ss >/dev/null 2>&1; then
        echo "[*] Sockets activos (ss):"
        ss -tunp 2>/dev/null || true
    elif command -v netstat >/dev/null 2>&1; then
        echo "[*] Sockets activos (netstat):"
        netstat -anp 2>/dev/null || true
    else
        echo "[!] Sin herramientas de sockets disponibles."
    fi

    echo "[*] Procesos activos:"
    ps aux 2>/dev/null || true
} | tee "$AUDIT_LOG"

echo "[✔] Auditoría guardada en: $AUDIT_LOG"
