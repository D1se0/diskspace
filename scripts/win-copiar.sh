#!/usr/bin/env bash
# Copia archivos a C:\diskspace-test\ en el cliente Windows de pruebas.
set -euo pipefail
raiz="$(cd "$(dirname "$0")/.." && pwd)"
set -a; . "$raiz/.env"; set +a
export SSHPASS="$DISKSPACE_WIN_PASS"
exec sshpass -e scp -q -o StrictHostKeyChecking=accept-new "$@" "$DISKSPACE_WIN_USER@$DISKSPACE_WIN_HOST:C:/diskspace-test/"
