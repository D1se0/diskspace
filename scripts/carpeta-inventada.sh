#!/usr/bin/env bash
# Crea una carpeta personal inventada, solo dentro de un contenedor.
set -euo pipefail
[ -f /.dockerenv ] || { echo "Solo dentro de un contenedor." >&2; exit 1; }
H="$1"
mk() { mkdir -p "$(dirname "$H/$1")"; fallocate -l "$2" "$H/$1"; touch -d "$3" "$H/$1"; }
for p in tienda blog api; do
  mk "p/$p/package.json" 1K "2 months ago"; mk "p/$p/package-lock.json" 90K "2 months ago"; mk "p/$p/src/index.js" 40K "2 months ago"
  for i in $(seq 1 60); do mk "p/$p/node_modules/m$i/index.js" 3M "3 months ago"; done
done
mk p/reciente/package.json 1K now; mk p/reciente/package-lock.json 9K now; mk p/reciente/node_modules/zreciente/index.js 6M now
for p in motor visor; do
  mk "p/$p/Cargo.toml" 1K "5 months ago"; mk "p/$p/Cargo.lock" 9K "5 months ago"; mk "p/$p/src/main.rs" 60K "5 months ago"
  mk "p/$p/target/debug/lib$p.rlib" 420M "5 months ago"
done
mk .npm/_cacache/content/a 380M "4 months ago"; mk .cache/pip/http/b 210M "7 months ago"
mk .ollama/models/blobs/sha256-1 900M "9 months ago"
mk Descargas/debian.iso 640M "14 months ago"; mk Descargas/editor.deb 90M "3 months ago"
mk Documentos/tesis.pdf 60M "2 years ago"; mk Imágenes/boda.jpg 300M "4 years ago"; mk Vídeos/viaje.mp4 700M "2 years ago"
mk "Documentos/Copia/boda (1).jpg" 300M "3 years ago"
mk .ssh/id_ed25519 1K "3 years ago"; mk .local/share/Trash/files/viejo.zip 250M "2 months ago"
mkdir -p "$H/.config"
printf 'XDG_DOWNLOAD_DIR="$HOME/Descargas"\nXDG_DOCUMENTS_DIR="$HOME/Documentos"\nXDG_PICTURES_DIR="$HOME/Imágenes"\nXDG_VIDEOS_DIR="$HOME/Vídeos"\n' > "$H/.config/user-dirs.dirs"
