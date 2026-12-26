#!/usr/bin/env bash
# Pasa clippy para Windows, compila aquí las pruebas del motor y las ejecuta en el cliente Windows de `.env`,
# dentro de un disco virtual propio (V:) con su propia papelera. Al acabar lo elimina.
# Uso: scripts/probar-windows.sh [-p crate…]
set -euo pipefail
cd "$(dirname "$0")/.."
que=("$@"); [ $# -gt 0 ] || que=(--workspace --exclude diskspace-desktop)
o="$(mktemp -d)"; trap 'rm -rf "$o"' EXIT
./scripts/contenedor.sh bash -c 'cargo xwin clippy --locked '"${que[*]}"' --all-targets --target x86_64-pc-windows-msvc -- -D warnings 2>&1 && cargo xwin test --no-run --locked '"${que[*]}"' --target x86_64-pc-windows-msvc 2>&1; r=$?; rm -f /cache/xwin/clang-cl; exit $r' >"$o/c" || { tail -40 "$o/c"; exit 1; }
l="$(sed -n 's/.*(\(\/cache.*\.exe\))/\1/p' "$o/c" | tr '\n' ' ')"; mkdir "$o/b"
docker run --rm -v diskspace-cache:/cache:ro -v "$o/b:/o" diskspace-build sh -c "cp $l /cache/target/x86_64-pc-windows-msvc/debug/diskspace.exe /o/"
tar czf "$o/pruebas.tgz" -C "$o/b" .
echo 'New-Item -ItemType Directory C:\diskspace-test -Force | Out-Null' | ./scripts/win.sh; ./scripts/win-copiar.sh "$o/pruebas.tgz"
cat > "$o/w.ps1" <<'X'
$v='C:\diskspace-test\pruebas.vhdx'; $g='C:\diskspace-test\disco.txt'; $mal=1
if((Test-Path V:\) -or (Test-Path $v)){'V: o el disco virtual ya existen: no se toca nada'; exit 1}
function disco($t){ Set-Content $g $t -Encoding ascii; diskpart /s $g | Out-Null; Remove-Item $g }
disco "create vdisk file=$v maximum=3072 type=expandable`nselect vdisk file=$v`nattach vdisk`ncreate partition primary`nformat fs=ntfs label=Diskspace quick`nassign letter=V"
try {
  if((Get-Volume V).FileSystemLabel -ne 'Diskspace'){throw 'no se ha creado el disco virtual'}
  New-Item -ItemType Directory V:\bin,V:\tmp | Out-Null; tar -xzf C:\diskspace-test\pruebas.tgz -C V:\bin
  # Nombre corto, como en los equipos de GitHub.
  fsutil 8dot3name set V: 0 | Out-Null; New-Item -ItemType Directory 'V:\temporal con nombre largo' | Out-Null
  $env:TEMP=(New-Object -ComObject Scripting.FileSystemObject).GetFolder('V:\temporal con nombre largo').ShortPath; $env:TMP=$env:TEMP; "Temporales en $env:TEMP"; $env:DISKSPACE_BIN='V:\bin\diskspace.exe'; Set-Location V:\tmp
  $j=Get-ChildItem V:\bin\*-*.exe | % { $s="V:\$($_.BaseName).txt"; $p=Start-Process $_.FullName -ArgumentList '--test-threads=2' -NoNewWindow -PassThru -RedirectStandardOutput $s -RedirectStandardError "$s.err"; $null=$p.Handle; [pscustomobject]@{p=$p;s=$s;n=$_.BaseName} }
  $mal=0
  foreach($x in $j){ if(!$x.p.WaitForExit(240000)){$x.p.Kill(); $x.p.WaitForExit()}; if($x.p.ExitCode){$mal++}; "== $($x.n): sale $($x.p.ExitCode)"; Get-Content $x.s -Encoding utf8 | ? {$_ -notmatch '\.\.\. ok$' -and $_} }
} finally { Set-Location C:\; disco "select vdisk file=$v`ndetach vdisk"; Remove-Item $v,C:\diskspace-test\pruebas.tgz }
exit $mal
X
./scripts/win.sh < "$o/w.ps1"
