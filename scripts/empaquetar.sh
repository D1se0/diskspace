#!/usr/bin/env bash
# Crea los paquetes de Linux o los instaladores de Windows, en contenedores.
# Uso: scripts/empaquetar.sh linux|windows [carpeta de salida]
# Con DISKSPACE_ACTUALIZACIONES, DISKSPACE_CLAVE_PUBLICA y TAURI_SIGNING_PRIVATE_KEY
# salen firmados para actualizarse. Sin ellas, no llevan actualizaciones.
set -euo pipefail
raiz="$(cd "$(dirname "$0")/.." && pwd)"
salida="${2:-$raiz/paquetes}"; mkdir -p "$salida"; salida="$(realpath "$salida")"
case "${1:-}" in
  linux) imagen=diskspace-paquetes; receta=Dockerfile.paquetes; volumen=diskspace-paquetes
    orden='npx tauri build --bundles deb,rpm,appimage --config "$ajustes" -- --locked
      (cd /src && cargo build --release --locked -p diskspace-cli)
      cp -v /cache/target/release/bundle/{deb/*.deb,rpm/*.rpm,appimage/*.AppImage}* /o
      tar -C /cache/target/release -czf /o/diskspace-terminal-linux-x86_64.tar.gz diskspace' ;;
  windows) imagen=diskspace-build; receta=Dockerfile; volumen=diskspace-cache
    # cargo-xwin guarda un enlace al clang que encuentra: no debe quedar en la caché.
    orden='trap "rm -f /cache/xwin/clang-cl" EXIT; rm -f /cache/xwin/clang-cl; mkdir -p /tmp/bin; cp /src/docker/clang-arm64 /tmp/bin/clang; export PATH=/tmp/bin:$PATH
      for t in x86_64 aarch64; do
        rustup target add $t-pc-windows-msvc
        npx tauri build --runner cargo-xwin --target $t-pc-windows-msvc --bundles nsis --config "$ajustes" -- --locked
        (cd /src && cargo xwin build --release --locked -p diskspace-cli --target $t-pc-windows-msvc)
        cp -v /cache/target/$t-pc-windows-msvc/release/bundle/nsis/*-setup.exe* /o
        cp -v /cache/target/$t-pc-windows-msvc/release/diskspace.exe /o/diskspace-terminal-windows-$t.exe
      done' ;;
  *) echo "Uso: $0 linux|windows [carpeta]" >&2; exit 2 ;;
esac
docker image inspect "$imagen" >/dev/null 2>&1 || docker build -t "$imagen" -f "$raiz/docker/$receta" "$raiz/docker"
# .env se tapa con un archivo vacío: las credenciales no entran en el contenedor.
docker run --rm -v "$raiz:/src" -v /dev/null:/src/.env:ro -v "$volumen:/cache" -v diskspace-cargo:/opt/cargo/registry -v "$salida:/o" \
  -e DISKSPACE_ACTUALIZACIONES -e DISKSPACE_CLAVE_PUBLICA -e TAURI_SIGNING_PRIVATE_KEY -e TAURI_SIGNING_PRIVATE_KEY_PASSWORD \
  -e CARGO_BUILD_JOBS="${TAREAS:-4}" -w /src/apps/desktop "$imagen" bash -c "
    set -euo pipefail
    ajustes=\"\$(node /src/scripts/publicar.mjs ajustes)\"
    rm -rf /cache/target/release/bundle /cache/target/*-pc-windows-msvc/release/bundle
    $orden"
