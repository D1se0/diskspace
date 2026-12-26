#!/usr/bin/env bash
# Enlaza las pruebas para macOS y las ejecuta con Darling, sin red y sin tocar este equipo.
# Cada prueba va en su propio proceso: Darling se cuelga cuando una falla.
# Uso: scripts/probar-macos.sh [crate…]
set -euo pipefail
cd "$(dirname "$0")/.."
crates=("$@"); [ $# -gt 0 ] || crates=(diskspace-core diskspace-platform diskspace-scan diskspace-classify diskspace-evidence diskspace-dupes diskspace-store diskspace-sesion diskspace-clean diskspace-cli)
# Lo que Darling no sabe hacer. Solo un Mac puede comprobarlo.
sin='export_bindings|^pruebas::(copias::(no_se|se_ret|siempre)|a_la_pap|dos_vent|el_historial|ida_y|lo_contenido|lo_protegido|restaurar|se_puede|un_cierre|vaciar)'
docker build -q -t diskspace-macos -f docker/Dockerfile.macos docker >/dev/null
docker build -q -t diskspace-darling -f docker/Dockerfile.darling docker >/dev/null
o="$(mktemp -d)"; trap 'rm -rf "$o"' EXIT
docker run --rm -v "$PWD:/src:ro" -v /dev/null:/src/.env:ro -v diskspace-macos:/cache -v diskspace-cargo:/opt/cargo/registry -v "$o:/o" -w /src \
  -e CARGO_PROFILE_DEV_DEBUG=0 -e CARGO_PROFILE_DEV_DEBUG_ASSERTIONS=false diskspace-macos bash -c '
  set -e; cargo zigbuild --locked --lib --bins --tests --target x86_64-apple-darwin --message-format=json '"$(printf -- '-p %s ' "${crates[@]}" diskspace-cli)"' >/tmp/m
  python3 -Ic "
import json,shutil,os
for l in open(\"/tmp/m\"):
  d=json.loads(l); e=d.get(\"executable\")
  if e: shutil.copy(e,\"/o/\"+(\"p_\" if d[\"profile\"][\"test\"] else \"\")+os.path.basename(e))"'
cat > "$o/una.sh" <<'X'
export TMPDIR=/Volumes/SystemRoot/w DISKSPACE_BIN=/Volumes/SystemRoot/o/diskspace; cd $TMPDIR
b=/Volumes/SystemRoot/o/$1; shift; $b "$@" 2>&1
X
# Con el límite de archivos de Docker, Darling no arranca.
darling() { docker run --rm --init --network none --ulimit nofile=4096:4096 --cap-add SYS_ADMIN --cap-add SYS_PTRACE --cap-add SYS_RESOURCE --cap-add SYS_NICE --cap-add NET_ADMIN \
  --device /dev/fuse --security-opt seccomp=unconfined --security-opt apparmor=unconfined --tmpfs /w:exec,mode=1777 --tmpfs /pre:exec,mode=755 -e DPREFIX=/pre/d -v "$o:/o:ro" diskspace-darling bash -c "$1"; }
uno() {
  local b=$1 lote=$2 partes=2
  # A un archivo: el servidor de Darling se queda con la salida y una tubería no se cerraría.
  darling "timeout 40 darling shell bash /Volumes/SystemRoot/o/una.sh $b --list </dev/null >/tmp/l 2>&1
    l=\$(sed -n 's/: test\$//p' /tmp/l | grep -vE '$sin' | awk 'NR%$partes==$lote')
    [ -s /tmp/l ] || echo 'FALLA no arranca $b'
    for t in \$l; do timeout -s KILL 150 darling shell bash /Volumes/SystemRoot/o/una.sh $b --exact \$t </dev/null >/tmp/r 2>&1
      if grep -q '1 passed' /tmp/r; then echo \"ok    \$t\"; else echo \"FALLA \$t\"; tail -15 /tmp/r; fi; done" 2>/dev/null
}
export -f darling uno; export o sin
(cd "$o" && ls p_*) | xargs -I{} printf '%s 0\n%s 1\n' {} {} | xargs -P"${TAREAS:-6}" -L1 bash -c 'uno "$0" "$1"' | tee "$o/todo"
bien=$(grep -c '^ok' "$o/todo" || true); mal=$(grep -c '^FALLA' "$o/todo" || true)
echo "macOS con Darling: $bien bien, $mal mal"; [ "$mal" = 0 ] && [ "$bien" -gt 0 ]
