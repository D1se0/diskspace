#!/usr/bin/env bash
# Cobertura de líneas de las crates que deciden. Falla por debajo del mínimo.
# Uso: scripts/contenedor.sh scripts/cobertura.sh [mínimo]
set -euo pipefail
minimo="${1:-90}"
rustup component add llvm-tools >/dev/null 2>&1
bin="$(dirname "$(find "$(rustc --print sysroot)" -name llvm-profdata | head -1)")"
dir="$(mktemp -d)"
export RUSTFLAGS="-Cinstrument-coverage" CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-target}/cobertura"
# Los programas de compilación también escriben un perfil: fuera del repositorio.
export LLVM_PROFILE_FILE="$dir/otros-%p.profraw"
mal=0
for crate in core classify clean dupes; do
  # Cada una se mide con sus propias pruebas.
  otra="$(echo 'core|classify|clean|dupes' | sed -E "s/(^|\|)$crate(\||$)/|/; s/^\||\|$//g")"
  exe="$(realpath "$(cargo test --no-run -p "diskspace-$crate" --lib 2>&1 | sed -n 's/.*(\(.*\)).*/\1/p' | tail -1)")"
  # Sin privilegios: el administrador puede leer lo que la prueba prohíbe.
  sin=(); [ "$(id -u)" != 0 ] || { chmod 777 "$dir"; sin=(setpriv --reuid 65534 --regid 65534 --clear-groups); }
  (cd "crates/diskspace-$crate" && LLVM_PROFILE_FILE="$dir/$crate-%p.profraw" "${sin[@]}" "$exe" --skip export_bindings) || { echo "las pruebas fallan"; exit 1; }
  "$bin/llvm-profdata" merge -sparse "$dir/$crate"-*.profraw -o "$dir/$crate.profdata"
  "$bin/llvm-cov" report "$exe" -instr-profile="$dir/$crate.profdata" --ignore-filename-regex='(registry|rustc|diskspace-(scan|platform|store|pruebas|'"$otra"')|pruebas[a-z_]*\.rs|/build/)' > "$dir/$crate.txt"
  echo "== diskspace-$crate"
  awk '/\.rs|TOTAL/ {printf "%-24s %s\n", $1, $10}' "$dir/$crate.txt"
  # Con DETALLE=1 lista las líneas que ninguna prueba ejecuta.
  [ -z "${DETALLE:-}" ] || "$bin/llvm-cov" show "$exe" -instr-profile="$dir/$crate.profdata" --ignore-filename-regex='(registry|rustc|diskspace-(scan|platform|store|pruebas|'"$otra"')|pruebas[a-z_]*\.rs|/build/)' | grep -E '^/|\| +0\|' || true
  total="$(awk '/TOTAL/ {gsub("%","",$10); print $10}' "$dir/$crate.txt")"
  awk -v t="$total" -v m="$minimo" 'BEGIN {exit !(t+0 < m)}' && { echo "por debajo del $minimo %"; mal=1; }
done
exit "$mal"
