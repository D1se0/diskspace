#!/usr/bin/env bash
# Instala, abre, actualiza y desinstala Diskspace en un sistema limpio, en un contenedor.
# Uso: scripts/probar-paquetes.sh <imagen> deb|rpm|appimage <versión instalada> <versión nueva> [salida]
# Las dos carpetas salen de empaquetar.sh; la nueva, además, de `publicar.mjs novedad`
# con la dirección https://actualizaciones.prueba. La clave debe ser de prueba.
set -euo pipefail
raiz="$(cd "$(dirname "$0")/.." && pwd)"
salida="${5:-$(mktemp -d)}"; mkdir -p "$salida"
# El de la imagen de empaquetado funciona en cualquier sistema.
node="$(mktemp)"; trap 'rm -f "$node"' EXIT
docker run --rm diskspace-paquetes cat /usr/local/bin/node > "$node"; chmod 755 "$node"
docker run --rm --hostname limpio --add-host actualizaciones.prueba:127.0.0.1 -e TIPO="$2" \
  -v "$raiz":/src:ro -v "$(realpath "$3")":/v1:ro -v "$(realpath "$4")":/v2:ro -v "$(realpath "$salida")":/o \
  -v "$node":/usr/local/bin/node:ro "$1" bash /src/scripts/dentro-paquetes.sh
