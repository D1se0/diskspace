#!/usr/bin/env bash
# Ejecuta PowerShell (leído de stdin) en el cliente Windows de pruebas.
# Las credenciales salen de .env; nunca se pasan como argumento ni se registran.
set -euo pipefail
raiz="$(cd "$(dirname "$0")/.." && pwd)"
set -a; . "$raiz/.env"; set +a
export SSHPASS="$DISKSPACE_WIN_PASS"
codificado="$( (printf '$ProgressPreference="SilentlyContinue";[Console]::OutputEncoding=[Text.Encoding]::UTF8;'; cat) | iconv -t UTF-16LE | base64 -w0)"
exec sshpass -e ssh -o StrictHostKeyChecking=accept-new -o ConnectTimeout=10 \
  "$DISKSPACE_WIN_USER@$DISKSPACE_WIN_HOST" "powershell -NoProfile -NonInteractive -EncodedCommand $codificado"
