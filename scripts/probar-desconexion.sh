#!/usr/bin/env bash
# Desconecta y reconecta un disco entre paso y paso, con el ejecutable real.
# Todo ocurre en memoria, dentro de un contenedor sin red.
# Uso: scripts/probar-desconexion.sh target/debug/diskspace
set -euo pipefail
exec docker run --rm -i --network none --read-only --cap-drop ALL --cap-add SYS_ADMIN --security-opt apparmor=unconfined \
  --tmpfs /casa --tmpfs /almacen --tmpfs /usb --tmpfs /tmp -e HOME=/casa -e XDG_DATA_HOME=/casa/d -e DISKSPACE_DATOS=/casa/r \
  -v "$(realpath "$1"):/diskspace:ro" diskspace-build bash -euo pipefail -s <<'P'
conecta(){ mount --bind /almacen /usb; }; quita(){ umount /usb; }
hay(){ grep -qF -- "$1" <<<"$2" || { printf 'FALLA: falta «%s» en:\n%s\n' "$1" "$2"; exit 1; }; }
no(){ ! grep -qF -- "$1" <<<"$2" || { printf 'FALLA: sobra «%s» en:\n%s\n' "$1" "$2"; exit 1; }; }
h(){ /diskspace historial --json; }
conecta; mkdir -p /usb/cosas/a /usb/cosas/b; echo uno >/usb/cosas/a/x; echo dos >/usb/cosas/b/x
# Entre el plan y la ejecución.
/diskspace plan /usb/cosas/a >/dev/null; quita
r=$(/diskspace apply 1 --confirmar 2>&1 || true); hay "su disco no está conectado" "$r"
[ -z "$(ls -A /usb)" ] || { echo "FALLA: ha escrito en el punto de montaje"; exit 1; }
conecta; [ "$(cat /usb/cosas/a/x)" = uno ]; echo "ok  entre el plan y la ejecución"
# Con algo en su papelera: ni se restaura ni se vacía, y al volver sigue ahí.
/diskspace plan /usb/cosas/a >/dev/null; /diskspace apply 2 --confirmar >/dev/null; [ ! -e /usb/cosas/a ]; quita
hay '"perdido"' "$(h)"; /diskspace restaurar 2 >/tmp/r 2>&1 || true; no "restaurado " "$(cat /tmp/r)"
/diskspace vaciar 2 --confirmar >/tmp/v 2>&1 || true; no "Borrado para siempre" "$(cat /tmp/v)"
[ -z "$(ls -A /usb)" ] || { echo "FALLA: ha escrito en el punto de montaje"; exit 1; }
conecta; hay '"en-papelera"' "$(h)"; /diskspace restaurar 2 >/dev/null; [ "$(cat /usb/cosas/a/x)" = uno ]
echo "ok  con algo en su papelera"
# Vuelve después y se vacía de verdad.
/diskspace plan /usb/cosas/b >/dev/null; /diskspace apply 3 --confirmar >/dev/null; quita; conecta
hay "Borrado para siempre" "$(/diskspace vaciar 3 --confirmar)"; [ -z "$(ls -A /usb/.Trash-0/files)" ]; [ "$(cat /usb/cosas/a/x)" = uno ]
echo "ok  vaciar después de reconectar"
P
