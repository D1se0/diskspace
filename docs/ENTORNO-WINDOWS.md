# Cliente Windows de pruebas

Consultado el 25-12-2026 por SSH. WinRM (5985 y 5986) no responde.

- Windows 11 Pro 10.0.26100, 64 bits, máquina virtual VMware
- 4 procesadores, 4 GB de RAM
- C: NTFS, **5,1 GB libres** de 63,2. E: NTFS, 26,9 GB libres de 36
- El usuario de pruebas es administrador local; la sesión SSH tiene nivel de integridad alto. Las pruebas del modo sin privilegios necesitarán otro nivel
- Rutas largas desactivadas (`LongPathsEnabled = 0`)
- WebView2 159.0.4402.78
- Git instalado. Sin Rust, Node ni compilador de C++
- El escritorio lo tenía abierto otro usuario

En la fase 2 pasaron allí 32 pruebas y el contraste de tamaños de `MEDIDAS.md`, con un disco VHDX propio ya eliminado. C: tenía 2,5 GB libres al terminar.

En la fase 1, dentro de `C:\diskspace-test\`: `diskspace.exe --version` y arranque de `diskspace-desktop.exe`, que siguió vivo 6 segundos. En una sesión sin escritorio WebView2 no llegó a iniciarse, así que la ventana quedó entonces sin verificar.

En una segunda sesión del 25-12-2026, el motor completo se ejecutó allí en discos VHDX propios (NTFS, FAT32 y exFAT), ya eliminados. El instalador se probó dentro de `C:\diskspace-test\app`. Al terminar se borraron la carpeta, los datos y la clave de registro de prueba. No hay confirmación de que se creara una instantánea.

El 26-12-2026, con permiso de su dueño, se activó Escritorio remoto a través del túnel SSH y se abrió la sesión del usuario de pruebas. Allí se vio y se usó la ventana por primera vez. Al terminar se cerró la sesión, se volvió a apagar Escritorio remoto y se quitaron la app, sus datos, las tareas programadas, el disco virtual y el certificado de prueba.

Para repetirlo:

- Motor: `scripts/probar-windows.sh`.
- Ventana: `scripts/recorridos-windows.sh 'C:\diskspace-test\app\diskspace-desktop.exe' carpeta-de-capturas`. Hace falta la app instalada y el usuario de pruebas con la sesión abierta.
