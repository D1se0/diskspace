#!/usr/bin/env bash
# Recorre la app compilada en el cliente Windows de `.env`, en WebView2, con una carpeta
# inventada en un disco virtual propio. Exige una sesión de escritorio abierta: la de ese usuario,
# o la de quien diga DISKSPACE_WIN_ESCRITORIO, con su permiso. El ejecutable va en C:\diskspace-test.
# Uso: scripts/recorridos-windows.sh <diskspace-desktop.exe instalado en Windows> [capturas]
set -euo pipefail
raiz="$(cd "$(dirname "$0")/.." && pwd)"; cd "$raiz"
exe="$1"; salida="${2:-$(mktemp -d)}"; mkdir -p "$salida"
set -a; . ./.env; set +a; export SSHPASS="$DISKSPACE_WIN_PASS"
fin() {
  ./scripts/win.sh 2>/dev/null <<'X' || true
Get-Process diskspace-desktop -EA 0 | ? Path -like 'C:\diskspace-test\*' | Stop-Process -Force; Start-Sleep 2
Unregister-ScheduledTask diskspace-recorridos -Confirm:$false -EA 0
$v='C:\diskspace-test\casa.vhdx'; $g='C:\diskspace-test\disco.txt'
if(Test-Path $v){ "select vdisk file=$v`ndetach vdisk" | Set-Content $g -Encoding ascii; diskpart /s $g | Out-Null; Remove-Item $g,$v }
Remove-Item C:\diskspace-test\recorridos.ps1,C:\diskspace-test\web -Recurse -EA 0
X
  kill "${tunel:-}" 2>/dev/null || true
}
trap fin EXIT
{ echo "\$exe='$exe'; \$quien='${DISKSPACE_WIN_ESCRITORIO:-$DISKSPACE_WIN_USER}'"; cat <<'X'; } | ./scripts/win.sh
$v='C:\diskspace-test\casa.vhdx'; $g='C:\diskspace-test\disco.txt'
if((Test-Path V:\) -or (Test-Path $v)){'V: o el disco virtual ya existen: no se toca nada'; exit 1}
"create vdisk file=$v maximum=12288 type=expandable`nselect vdisk file=$v`nattach vdisk`ncreate partition primary`nformat fs=ntfs label=Diskspace quick`nassign letter=V" | Set-Content $g -Encoding ascii
diskpart /s $g | Out-Null; Remove-Item $g
if((Get-Volume V).FileSystemLabel -ne 'Diskspace'){'no se ha creado el disco virtual'; exit 1}
# Sin estas carpetas, WebView2 no abre el puerto de depuración.
New-Item -ItemType Directory V:\Users\ana\AppData\Local,V:\Users\ana\AppData\Roaming | Out-Null
function mk($r,$n,$dias){ $f="V:\Users\ana\$r"; $d=Split-Path $f; if(!(Test-Path -LiteralPath $d)){New-Item -ItemType Directory $d -Force | Out-Null}
 $s=[IO.File]::Create($f); $s.SetLength($n); $s.Close(); [IO.File]::SetLastWriteTime($f,(Get-Date).AddDays(-$dias)) }
foreach($p in 'tienda','blog','api'){ mk "p\$p\package.json" 1KB 60; mk "p\$p\package-lock.json" 90KB 60; mk "p\$p\src\index.js" 40KB 60
 1..60 | % { mk "p\$p\node_modules\m$_\index.js" 3MB 90 } }
mk 'p\reciente\package.json' 1KB 0; mk 'p\reciente\package-lock.json' 9KB 0; mk 'p\reciente\node_modules\zreciente\index.js' 6MB 0
foreach($p in 'motor','visor'){ mk "p\$p\Cargo.toml" 1KB 150; mk "p\$p\Cargo.lock" 9KB 150; mk "p\$p\src\main.rs" 60KB 150; mk "p\$p\target\debug\lib$p.rlib" 420MB 150 }
mk 'AppData\Local\npm-cache\_cacache\content\a' 380MB 120; mk 'AppData\Local\pip\Cache\http\b' 210MB 210
mk '.ollama\models\blobs\sha256-1' 900MB 270; mk 'Downloads\debian.iso' 640MB 420; mk 'Documents\tesis.pdf' 60MB 730
mk 'Pictures\boda.jpg' 300MB 1460; mk 'Videos\viaje.mp4' 700MB 730; mk 'Documents\Copia\boda (1).jpg' 300MB 1095; mk '.ssh\id_ed25519' 1KB 1095
@"
`$env:USERPROFILE='V:\Users\ana'; `$env:DISKSPACE_DATOS='V:\datos'; `$env:WEBVIEW2_USER_DATA_FOLDER='C:\diskspace-test\web'
`$env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS='--remote-debugging-port=19555'
Start-Process '$exe'
"@ | Set-Content C:\diskspace-test\recorridos.ps1 -Encoding utf8
$a=New-ScheduledTaskAction -Execute powershell.exe -Argument '-NoProfile -WindowStyle Hidden -ExecutionPolicy Bypass -File C:\diskspace-test\recorridos.ps1'
$p=New-ScheduledTaskPrincipal -UserId "$env:COMPUTERNAME\$quien" -LogonType Interactive
Register-ScheduledTask diskspace-recorridos -Action $a -Principal $p -Force | Out-Null; Start-ScheduledTask diskspace-recorridos
1..40 | % { if(!(Get-Process diskspace-desktop -EA 0 | ? SessionId -ne 0)){Start-Sleep -Milliseconds 500} }
if(!(Get-Process diskspace-desktop -EA 0 | ? SessionId -ne 0)){'la app no se ha abierto: ¿hay sesión de escritorio?'; exit 1}
1..40 | % { if(!(Get-NetTCPConnection -LocalPort 19555 -State Listen -EA 0)){Start-Sleep -Milliseconds 500} }; Start-Sleep 2
X
sshpass -e ssh -N -o ExitOnForwardFailure=yes -L 127.0.0.1:19333:127.0.0.1:19555 "$DISKSPACE_WIN_USER@$DISKSPACE_WIN_HOST" & tunel=$!
sleep 2
CDP=http://127.0.0.1:19333 node apps/desktop/pruebas/real.mjs windows "$salida"
