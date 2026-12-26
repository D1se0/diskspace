#!/usr/bin/env bash
# Solo diskspace-clean puede modificar archivos del usuario.
# clippy.toml cubre la biblioteca estándar; esto cubre lo que clippy no ve:
# excepciones locales, crates de terceros y llamadas directas al sistema.
set -euo pipefail
cd "$(dirname "$0")/.."
patron='allow\([^)]*disallowed_methods|\btrash::|remove_dir_all::|\b(unlink|unlinkat|rmdir|renameat2?|ftruncate)\s*\(|\b(DeleteFile|MoveFile|ReplaceFile|RemoveDirectory|SHFileOperation|SetFileInformationByHandle)[A-Za-z]*\b|IFileOperation|trashItem'
if grep -rnE --include='*.rs' "$patron" crates apps/desktop/src-tauri/src --exclude-dir=diskspace-clean --exclude-dir=diskspace-pruebas --exclude-dir=target; then
  echo 'ERROR: operación destructiva fuera de diskspace-clean' >&2
  exit 1
fi
for d in crates/* apps/desktop/src-tauri; do
  [ "$d" = crates/diskspace-clean ] && continue
  # diskspace-pruebas crea carpetas temporales: solo puede ser dependencia de desarrollo.
  if awk '/^\[/{s=$0} /^diskspace-pruebas/ && s!="[dev-dependencies]"{m=1} END{exit !m}' "$d/Cargo.toml"; then
    echo "ERROR: $d usa diskspace-pruebas fuera de [dev-dependencies]" >&2; exit 1
  fi
  [ "$d" = crates/diskspace-pruebas ] && continue
  if [ -e "$d/clippy.toml" ] || [ -e "$d/.clippy.toml" ]; then echo "ERROR: $d no puede tener su propio clippy.toml" >&2; exit 1; fi
  grep -qzP '\[lints\]\nworkspace = true' "$d/Cargo.toml" || { echo "ERROR: $d no hereda los lints" >&2; exit 1; }
done
echo 'Sin operaciones destructivas fuera de diskspace-clean'
