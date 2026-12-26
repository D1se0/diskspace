#!/usr/bin/env bash
# Diskspace solo puede usar la red para buscar actualizaciones, y solo desde la app.
# Uso: scripts/comprobar-red.sh [ejecutable de escritorio]
# Con un ejecutable, además lo recorre entero anotando cada conexión que intenta.
set -euo pipefail
cd "$(dirname "$0")/.."
patron='^(reqwest|hyper|ureq|curl|curl-sys|isahc|attohttpc|rustls|native-tls|openssl|tokio-tungstenite|tungstenite|quinn|h2|socket2|mio) '
for c in crates/*; do
  n="$(basename "$c")"
  arbol="$(cargo tree --locked -q -e normal --target all --prefix none -p "$n")"
  if grep -E "$patron" <<<"$arbol"; then echo "ERROR: $n depende de una biblioteca de red" >&2; exit 1; fi
done
if grep -rnE --include='*.rs' 'std::net|TcpStream|UdpSocket' crates apps/desktop/src-tauri/src; then echo 'ERROR: uso directo de la red' >&2; exit 1; fi
if grep -rnE '\b(fetch|XMLHttpRequest|WebSocket|EventSource|sendBeacon)\b *\(' apps/desktop/src; then echo 'ERROR: la interfaz no puede usar la red' >&2; exit 1; fi
echo 'Solo la app de escritorio lleva bibliotecas de red'
[ $# -gt 0 ] || exit 0

exe="$(realpath "$1")"; salida="$(mktemp -d)"
docker build -q -t diskspace-red - >/dev/null <<'D'
FROM diskspace-build
RUN apt-get update && apt-get install -y --no-install-recommends strace && rm -rf /var/lib/apt/lists/*
D
docker run --rm --cap-add SYS_PTRACE -v "$PWD":/src:ro -v "$exe":/app/real:ro -v "$salida":/o diskspace-red bash -c '
  export HOME=/home/ana LANG=C.UTF-8 LIBGL_ALWAYS_SOFTWARE=1 DISPLAY=:9 TAURI_AUTOMATION=true TAURI_WEBVIEW_AUTOMATION=true
  /src/scripts/carpeta-inventada.sh $HOME
  printf "#!/bin/sh\nexec strace -f --seccomp-bpf -qq -e trace=connect,sendto,sendmsg,sendmmsg,bind -o /o/red.txt /app/real \"\$@\"\n" > /app/diskspace; chmod +x /app/diskspace
  Xvfb :9 -screen 0 1920x1080x24 >/dev/null 2>&1 & sleep 1
  dbus-run-session -- bash -c "WebKitWebDriver --port=4444 >/dev/null 2>&1 & sleep 0.5; node /src/apps/desktop/pruebas/real.mjs /app/diskspace /o"' > "$salida/recorrido.txt" || true
# El arranque se mide aparte: con el rastreo tarda más.
grep -c '^ok' "$salida/recorrido.txt" | sed 's/$/ recorridos hechos/'
grep FALLA "$salida/recorrido.txt" | grep -vE 'arranque|fluidez' && exit 1
# El propio control de la prueba usa 127.0.0.1; eso no sale del equipo.
echo "$(grep -c AF_UNIX "$salida/red.txt") conexiones locales anotadas"
if grep -E 'AF_INET6?' "$salida/red.txt" | grep -vE '127\.0\.0\.1|"::1"'; then echo 'ERROR: conexiones al exterior' >&2; exit 1; fi
echo 'Ninguna conexión al exterior'
