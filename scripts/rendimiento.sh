#!/usr/bin/env bash
# Mide esta versión y, si se da otra carpeta con el código anterior, avisa de lo
# que sea más de un 10 % más lento. No hace fallar el CI: las máquinas
# compartidas varían demasiado para eso.
# Uso: scripts/rendimiento.sh [carpeta del código anterior]
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"
export CRITERION_HOME="$CARGO_TARGET_DIR/criterion"
DISKSPACE_DATOS="$(mktemp -d)"
export DISKSPACE_DATOS
medir() { cargo bench --locked -p diskspace-sesion --bench rendimiento -- --noplot "$@" </dev/null; }
if [ $# -eq 0 ]; then medir; exit; fi
if [ ! -f "$1/crates/diskspace-sesion/benches/rendimiento.rs" ]; then
  echo "La versión anterior no tiene medidas: no hay con qué comparar."; exit 0
fi
(cd "$1" && medir --save-baseline anterior)
medir --baseline anterior
python3 - "$CRITERION_HOME" <<'P'
import json, pathlib, sys
lentos = 0
for f in sorted(pathlib.Path(sys.argv[1]).glob("*/*/change/estimates.json")):
    m = json.loads(f.read_text())["median"]
    cambio, minimo = m["point_estimate"], m["confidence_interval"]["lower_bound"]
    # Solo si hasta el extremo favorable del intervalo pasa del 10 %.
    mal = minimo > 0.10
    lentos += mal
    texto = f"{f.parts[-3]}: {cambio:+.1%} (al menos {minimo:+.1%})"
    print(f"::warning title=Más lento::{texto}" if mal else f"ok  {texto}")
print(f"{lentos} medidas más de un 10 % más lentas")
P
