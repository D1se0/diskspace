#!/usr/bin/env bash
# Recorre la app compilada, en su motor de Linux (WebKitGTK), con una carpeta inventada.
# Todo ocurre en un contenedor sin red: mover, deshacer y borrar no tocan este equipo.
# Uso: scripts/recorridos-reales.sh <ejecutable> [carpeta para las capturas]
set -euo pipefail
raiz="$(cd "$(dirname "$0")/.." && pwd)"
exe="$(realpath "$1")"
salida="$(realpath "${2:-$(mktemp -d)}")"
docker run --rm --network none -e CI -v "$raiz":/src:ro -v "$exe":/app/diskspace:ro -v "$salida":/o diskspace-build bash -c '
  set -e
  export HOME=/home/ana LANG=C.UTF-8 LIBGL_ALWAYS_SOFTWARE=1 DISPLAY=:9 TAURI_AUTOMATION=true TAURI_WEBVIEW_AUTOMATION=true
  /src/scripts/carpeta-inventada.sh $HOME
  Xvfb :9 -screen 0 1920x1080x24 >/dev/null 2>&1 &
  sleep 1
  dbus-run-session -- bash -c "WebKitWebDriver --port=4444 >/o/driver.log 2>&1 & sleep 0.5; node /src/apps/desktop/pruebas/real.mjs /app/diskspace /o"
'
