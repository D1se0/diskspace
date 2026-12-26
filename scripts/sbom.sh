#!/usr/bin/env bash
# Lista de componentes (SBOM, CycloneDX) de la app, la terminal y la interfaz.
# Uso: scripts/sbom.sh <carpeta de salida>. Necesita cargo-cyclonedx y npm.
set -euo pipefail
cd "$(dirname "$0")/.."
o="${1:?Uso: $0 <carpeta>}"; mkdir -p "$o"; o="$(realpath "$o")"
limpiar() { find crates apps/desktop/src-tauri -name diskspace-sbom.json -delete; }
trap limpiar EXIT
cargo cyclonedx --format json --target all --override-filename diskspace-sbom
mv apps/desktop/src-tauri/diskspace-sbom.json "$o/diskspace-app.cdx.json"
mv crates/diskspace-cli/diskspace-sbom.json "$o/diskspace-terminal.cdx.json"
(cd apps/desktop && npm sbom --package-lock-only --omit dev --sbom-format cyclonedx) > "$o/diskspace-interfaz.cdx.json"
for f in "$o"/*.cdx.json; do
  node -e 'const b=JSON.parse(require("fs").readFileSync(process.argv[1]));if(b.bomFormat!=="CycloneDX"||!b.components.length)process.exit(1);console.log(process.argv[1].split(/[\\/]/).pop(),b.components.length,"componentes")' "$f"
done
