#!/usr/bin/env bash
# Ejecuta un binario de pruebas de diskspace-clean aislado: sin red, sin
# privilegios, con el sistema en solo lectura y varios discos en memoria.
# Uso: scripts/probar-limpieza.sh <binario> [argumentos]
set -euo pipefail
exe="$(realpath "$1")"; shift
mio="uid=1000,gid=1000,mode=700"
# `DISKSPACE_BIN` es el ejecutable que usan las pruebas de la terminal.
bin=(); [ -z "${DISKSPACE_BIN:-}" ] || bin=(-v "$(realpath "$DISKSPACE_BIN"):/diskspace:ro" -e DISKSPACE_BIN=/diskspace)
exec docker run --rm --network none --read-only --user 1000:1000 --cap-drop ALL --security-opt no-new-privileges \
  --tmpfs /tmp:mode=1777 --tmpfs "/casa:$mio" --tmpfs "/casa/fuera/disco:$mio" --tmpfs "/usb:$mio" \
  --tmpfs "/raro:$mio" --tmpfs "/lleno:$mio,size=1m" --tmpfs "/registro:$mio,size=1m" \
  -e HOME=/casa -e XDG_DATA_HOME=/casa/.local/share -e DISKSPACE_DISCOS=1 -e LLVM_PROFILE_FILE \
  "${bin[@]}" -v "$exe:/prueba:ro" -w /tmp diskspace-build /prueba "$@"
