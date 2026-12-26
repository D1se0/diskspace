#!/usr/bin/env bash
# Ejecuta una orden dentro del entorno de compilación aislado.
set -euo pipefail
raiz="$(cd "$(dirname "$0")/.." && pwd)"
# .env se tapa con un archivo vacío: las credenciales no entran en el contenedor.
exec docker run --rm -v "$raiz:/src" -v /dev/null:/src/.env:ro -v diskspace-cache:/cache -v diskspace-cargo:/opt/cargo/registry \
  -e DETALLE -e CARGO_BUILD_JOBS="${TAREAS:-4}" -w /src diskspace-build "$@"
