#!/usr/bin/env bash
# La parte de probar-paquetes.sh que se ejecuta dentro del contenedor.
set -euo pipefail
[ -f /.dockerenv ] || { echo 'solo dentro de un contenedor' >&2; exit 2; }
export DEBIAN_FRONTEND=noninteractive LANG=C.UTF-8
di() { printf 'ok    %s\n' "$*"; }
falla() { printf 'FALLA %s\n' "$*"; exit 1; }
if command -v apt-get >/dev/null; then
  apt-get update -qq
  poner() { apt-get install -y -qq --no-install-recommends "$@" >/tmp/poner.log 2>&1 || { tail -20 /tmp/poner.log; exit 1; }; }
else
  poner() { dnf install -y -q --nogpgcheck --setopt=install_weak_deps=False "$@" >/tmp/poner.log 2>&1 || { tail -20 /tmp/poner.log; exit 1; }; }
fi
case "$TIPO" in
  deb) poner /v1/*.deb; exe=/usr/bin/diskspace-desktop ;;
  rpm) poner /v1/*.rpm; exe=/usr/bin/diskspace-desktop ;;
  appimage) exe=/home/ana/Diskspace.AppImage ;;
esac
# Con solo lo que trae el paquete tiene que poder arrancar.
[ "$TIPO" = appimage ] || { ! ldd "$exe" | grep 'not found' || falla 'faltan bibliotecas'; di "instalado con sus dependencias en $(. /etc/os-release; echo "$PRETTY_NAME")"; }
if command -v apt-get >/dev/null; then
  poner xvfb dbus-x11 openssl ca-certificates sudo webkit2gtk-driver fonts-noto-core procps imagemagick
else poner xorg-x11-server-Xvfb dbus-daemon openssl ca-certificates sudo /usr/bin/WebKitWebDriver google-noto-sans-fonts procps-ng ImageMagick; fi
useradd -m ana; echo 'ana ALL=(ALL) NOPASSWD: ALL' > /etc/sudoers.d/ana
[ "$TIPO" != appimage ] || install -o ana -m 755 /v1/*.AppImage "$exe"

# Una autoridad de prueba y un certificado suyo, solo dentro de este contenedor.
mkdir /tls; cd /tls
openssl req -x509 -newkey rsa:2048 -nodes -days 2 -subj /CN=Prueba -keyout ca.key -out ca.pem 2>/dev/null
openssl req -newkey rsa:2048 -nodes -subj /CN=actualizaciones.prueba -keyout clave.pem -out peticion.pem 2>/dev/null
printf 'subjectAltName=DNS:actualizaciones.prueba\nextendedKeyUsage=serverAuth\n' > ext
openssl x509 -req -in peticion.pem -CA ca.pem -CAkey ca.key -CAcreateserial -days 2 -extfile ext -out cert.pem 2>/dev/null; chmod a+r *; cd /
if [ -d /usr/local/share/ca-certificates ]; then cp /tls/ca.pem /usr/local/share/ca-certificates/prueba.crt; update-ca-certificates >/dev/null 2>&1
else cp /tls/ca.pem /etc/pki/ca-trust/source/anchors/prueba.pem; update-ca-trust; fi
sysctl -qw net.ipv4.ip_unprivileged_port_start=0 2>/dev/null || true

Xvfb :9 -screen 0 1280x800x24 >/dev/null 2>&1 & sleep 1
cat > /tmp/caso.sh <<'C'
export HOME=/home/ana DISPLAY=:9 LIBGL_ALWAYS_SOFTWARE=1 TAURI_AUTOMATION=true TAURI_WEBVIEW_AUTOMATION=true APPIMAGE_EXTRACT_AND_RUN=1 LANG=C.UTF-8
driver=$(command -v WebKitWebDriver || ls /usr/lib*/*/webkit2gtk-4*/WebKitWebDriver /usr/lib*/webkit2gtk-4*/WebKitWebDriver 2>/dev/null | head -1)
cd "$HOME"; "$driver" --port=4444 >/dev/null 2>&1 & sleep 0.5
node /src/apps/desktop/pruebas/actualizar.mjs "$@" /tmp/o; r=$?
sleep 2; pgrep -fa 'diskspace-desktop|Diskspace' > /tmp/o/procesos || true; exit $r
C
mkdir /tmp/o; chown ana /tmp/o
caso() { runuser -u ana -- dbus-run-session -- bash /tmp/caso.sh "$exe" "$@" || { cp /tmp/o/* /o/ 2>/dev/null; exit 1; }; pkill -f 'diskspace-desktop|Diskspace.AppImage|WebKitWebDriver' || true; sleep 0.5; }
datos=/home/ana/.local/share/app.diskspace.desktop
cual() { case "$TIPO" in deb) dpkg-query -W -f '${Version}' diskspace ;; rpm) rpm -qf --qf '%{VERSION}' "$exe" ;; *) sha256sum "$exe" | cut -c1-12 ;; esac; }

caso version 0.1.0 .
caso apagada /v2
caso sin-red /v2
antes="$(cual)"
caso manipulada /v2
[ "$(cual)" = "$antes" ] || falla 'se instaló un paquete manipulado'; di 'el paquete manipulado no se instala'
[ -s "$datos/historial.db" ] || falla 'no hay registro'
caso actualiza /v2
grep -q . /tmp/o/procesos || falla 'no se reinició'; di 'se reinicia sola'
[ "$(cual)" != "$antes" ] || falla 'sigue la versión anterior'
caso version 0.1.1 .
[ -s "$datos/historial.db" ] || falla 'la actualización perdió los datos'; di 'los datos siguen tras actualizar'
case "$TIPO" in deb) apt-get remove -y -qq diskspace >/dev/null 2>&1 ;; rpm) dnf remove -y -q "$(rpm -qf --qf '%{NAME}' "$exe")" >/dev/null 2>&1 ;; *) rm "$exe" ;; esac
[ ! -e "$exe" ] && [ -z "$(find /usr/bin /usr/lib /usr/share /opt -iname '*diskspace*' 2>/dev/null)" ] || falla "quedan restos: $(find /usr /opt -iname '*diskspace*')"
[ -s "$datos/historial.db" ] || falla 'desinstalar borró los datos sin preguntar'
di 'desinstalado: sin restos en el sistema y sin tocar los datos'
cp /tmp/o/*.png /o/
