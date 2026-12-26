# Medidas de la fase 2

25-12-2026. Compilación *release*. Son cifras de estos equipos, no promesas.

## Objetivos

Un millón de archivos sintéticos (50.000 carpetas de módulo, 20 archivos en cada una), ext4, máquina virtual VMware con 8 procesadores (i7-13620H) y 5,4 GB de RAM. **No consta que el disco sea NVMe**: el sistema virtual lo anuncia como rotacional.

| Objetivo | Límite | Medido |
|---|---|---|
| Primeros resultados | 1 s | 1–4 ms |
| Escaneo completo, caché del sistema vacía | 60 s | 3,4–4,2 s con 16 hilos; 9,8 s con 4 |
| Escaneo completo, en caliente | 60 s | 1,3 s |
| Memoria del proceso | 600 MB | 50 MB |
| Cancelar | 300 ms | Dentro del límite en una prueba automática |

Los nombres del conjunto se repiten mucho, y eso favorece la memoria. En el disco real del equipo de desarrollo, con 1,69 millones de archivos, fueron 112 MB y 7,1 s. Fotogramas y arranque de la app se miden cuando la interfaz use el escáner.

Windows 11 (máquina virtual, 4 procesadores, 4 GB): 100.000 archivos en 0,23–0,43 s y 17 MB, en caliente. No hay medida en frío ni con un millón: no cabe en su disco.

Repetir: `cargo run --release -p diskspace-pruebas -- target/sintetico 1000000` y `diskspace scan target/sintetico --json` (campo `medidas`).

## Contraste con las herramientas del sistema

| Caso | Diskspace | Referencia |
|---|---|---|
| ext4, un millón de archivos | 5.016.674.304 | `du`: igual |
| ext4, disco entero | 48.703.635.456 | `du -x`: igual. 12,8 MB menos que `df` |
| Btrfs con zstd, reflinks y subvolumen | 167.788.544 | `du`: igual |
| XFS con reflinks | 115.343.360 | `du`: igual |
| overlayfs (contenedor) | 3.060.023.296 | `du -x`: igual |
| NTFS, 100.000 archivos | 162.467.192 lógicos | `robocopy`: igual |
| NTFS comprimido, disperso y con enlaces duros | crece 25.165.840 | El volumen: 25.169.920 (4 KB de índice) |

`du` cuenta los reflinks dos veces, y Diskspace también: en ese caso avisa de que la cifra es un máximo.

## Errores que encontraron estas pruebas

| Error | Corrección |
|---|---|
| NTFS no dice al listar que un archivo tiene otro nombre fuera de lo analizado; se prometía espacio de más | Se consulta desde 1 MB; por debajo, la cifra lleva «hasta» |
| Un volumen montado en una carpeta de Windows no se aceptaba como raíz | Se entra solo si es la raíz pedida |
| Un archivo suelto montado desde otro volumen se sumaba | Se excluye, igual que las carpetas |

## Fase 3

| Medida | Objetivo | Resultado |
|---|---|---|
| Ventana de la app visible, Linux con dibujo por software | 2 s | 1,0 s |
| Leer, identificar y comprobar el disco del equipo de desarrollo | — | 2,5–3,5 s en la terminal |
| Memoria del proceso principal de la app con ese disco | 600 MB | 268 MB, más 415 MB de WebKitGTK |
| `C:\` del cliente Windows | — | 13,9 s, de los que 12,5 s son lectura; 45 s la primera vez |
| Restart Manager, 2.000 archivos | — | 0,14–0,40 s |
| Cobertura de líneas | 90 % | `core` 96,6 %, `classify` 94,7 % (`scripts/cobertura.sh`) |
| Citas de las reglas confirmadas en su fuente | todas las obligatorias | 84 reglas, 63 fuentes, 0 sin confirmar |

Error que encontraron las pruebas en Windows: un enlace simbólico hacia una caché no contaba como dependencia, porque el sistema devuelve el destino sin el prefijo `\\?\`.

## Fase 4

Todo en Linux, dentro de contenedores sin red y con discos en memoria.

| Prueba | Resultado |
|---|---|
| Cierre forzado del ejecutable en momentos al azar | 160 cierres en 180 intentos, 120 carpetas en cada uno: ningún archivo perdido ni duplicado, y el registro coincide con el disco |
| Cierre forzado en cada paso | Ficha creada, ficha escrita, movido, devuelto, borrado parcial y borrado: superados |
| Disco desmontado entre pasos y vuelto a conectar | Superado (`scripts/probar-desconexion.sh`) |
| Archivo sustituido o abierto, disco lleno, registro dañado o sin espacio, disco sin papelera | Superados (`scripts/probar-limpieza.sh`) |
| App real: mover, deshacer y comparar toda la carpeta | Idéntica |
| Preparar el plan de una carpeta con 100.000 archivos | 0,86 s |
| Moverla a la papelera, con su nueva comprobación | 0,72 s |
| Borrarla para siempre | 2,1 s |
| Cobertura de líneas | `core` 96,6 %, `classify` 91,6 %, `clean` 92,6 % |

Errores que encontraron estas pruebas, ya corregidos:

- Un cierre justo al crear la ficha de la papelera dejaba una ficha vacía.
- Si otro programa cambiaba una carpeta mientras se movía y volvía a ocupar su sitio, el registro olvidaba que el contenido estaba en la papelera.
- Con el disco desconectado, un borrado a mitad podía figurar como hecho, y algo recuperable quedar como perdido para siempre.

## Fase 5

En Linux. Tiempos sobre el disco del sistema: 726.987 archivos.

| Prueba | Resultado |
|---|---|
| Buscar un nombre, un filtro o varios | 7 a 72 ms; la página siguiente, menos de 1 ms |
| Reunir 20 GB | 0,03 ms |
| Memoria máxima al analizar y buscar en todo el disco, por terminal | 86 MB |
| Proyectos y su repositorio (3) | 5 ms |
| Recorridos de la interfaz, con datos de ejemplo | 77 de 77: 34 de uso, 1 de fluidez y 42 de accesibilidad con axe en claro y oscuro |
| Fluidez con un millón de archivos | peor fotograma 49,9 ms |
| Retirar duplicados y deshacer en la app real | carpeta idéntica |
| Comparar tras quitar un archivo y añadir otro en la app real | señala los dos con su tamaño |
| Duplicados: siempre queda una copia | superado, con grupos y elecciones al azar |
| Cobertura de líneas | `core` 96,6 %, `classify` 91,2 %, `clean` 92,7 %, `dupes` 93,8 % |

## Fase 6

En Linux, sin tarjeta gráfica. La app real se mide en WebKitGTK dentro de un contenedor.

| Prueba | Resultado |
|---|---|
| Arranque hasta poder elegir | 1,4 s. **Las primeras aperturas tras compilar tardaron de 1,8 a 2,2 s**, y ahí no siempre se cumple el objetivo de 2 s. Causa sin confirmar |
| Abrir y cerrar una capa en WebKitGTK | mediana 16 ms; peor fotograma normal, de 17 a 34 ms; uno suelto de 82 ms |
| Un millón de archivos, en Chromium | peor fotograma de 50 a 67 ms. Con otras pruebas recién terminadas llegó una vez a 100 ms, el límite |
| Analizar 60.000 archivos en memoria | 162 ms |
| Buscar por nombre entre 60.000 | 2,3 ms; con filtros, 4,8 ms |
| Primera página de la lista | 1,4 µs |
| Aviso de regresión | comprobado con una copia ralentizada a propósito: avisó de +54 % y +27 % |
| Recorridos de la interfaz | 81 de 81 |
| Recorridos de la app compilada | 9 de 10 en la última pasada: el arranque dio 2.050 ms en la primera apertura |
| Cobertura de líneas | `core` 96,6 %, `classify` 91,2 %, `clean` 92,7 %, `dupes` 93,8 % |

Para repetirlo: `scripts/recorridos-reales.sh` y `scripts/rendimiento.sh <carpeta con la versión anterior>`.

## Fase 7

Paquetes de la 0.1.0 y ciclo completo en contenedores recién creados, sin nada de Diskspace antes. La actualización va de la 0.1.0 a una 0.1.1 de prueba, por https y con una clave desechable.

| Sistema limpio | Paquete | Instala y abre | Sin red | Rechaza un paquete manipulado | Actualiza y se reinicia | Desinstala sin restos y sin tocar los datos |
|---|---|---|---|---|---|---|
| Ubuntu 22.04 | `.deb` | sí | sí | sí | sí | sí |
| Ubuntu 22.04 | AppImage | sí | sí | sí | sí | sí |
| Ubuntu 24.04 | `.deb` | sí | sí | sí | sí | sí |
| Debian 13 | `.deb` | sí | sí | sí | sí | sí |
| Fedora 43 | `.rpm` | sí | sí | sí | sí | sí |
| Windows 11, no limpio | NSIS x64 | instala en 1,9 s y arranca; ventana sin ver | sin verificar | sin verificar | sin verificar | sí; queda su clave de registro |
| macOS | DMG | sin verificar | | | | |

| Paquete | Tamaño |
|---|---|
| `.deb` y `.rpm` | 7,9 MB |
| AppImage | 85,7 MB: lleva dentro el motor web |
| Instalador de Windows | 5,4 MB en x64 y 4,8 MB en ARM64 |
| Terminal de Linux, comprimida | 2,7 MB |

| Prueba | Resultado |
|---|---|
| Recorridos de la interfaz | 87 de 87 |
| Recorridos de la app compilada | 10 de 10 con el equipo libre: arranque en 1,74 y 1,44 s. **Con una compilación en marcha, el arranque no llegó al objetivo de 2 s** |
| Cobertura de líneas | `core`, `classify` y `clean` superan el 90 % exigido; `dupes` 93,8 % |
| Conexiones al recorrer la app entera, anotadas con `strace` | ninguna sale del equipo |
| Con las actualizaciones apagadas | ninguna petición |
| Petición de búsqueda | no lleva versión ni datos de la persona |
| Componentes en el SBOM | 512 en la app, 121 en la terminal, 3 en la interfaz |

Para repetirlo: [PUBLICAR](PUBLICAR.md) y `scripts/comprobar-red.sh`.

## Windows y macOS (25 y 26-12-2026)

| Dónde | Qué | Resultado |
|---|---|---|
| Windows 11, disco virtual NTFS | Todas las pruebas del motor y la terminal, 152 | pasan; antes de corregir la identidad de archivos, la limpieza omitía todo |
| Windows 11, disco virtual NTFS | Terminal: plan, papelera, historial y restaurar | el archivo vuelve con su contenido |
| Windows 11, FAT32 y exFAT virtuales | Terminal: plan y aplicar | dice que no hay papelera y no toca nada |
| Windows 11 | App instalada y abierta 8 s | ninguna conexión |
| Windows 11, WebView2 159 | Diez recorridos de la app instalada sobre una carpeta inventada en un disco virtual | 9 de 10: mapa, texto al 200 %, mover, deshacer, buscar, duplicados, proyectos, informe y borrar. **Falla el arranque** |
| Windows 11 | Arranque hasta la primera pantalla completa, siete medidas en una máquina virtual de 4 GB por Escritorio remoto | 3,0; 3,7; 4,0; 4,1; 4,1; 5,6 y 13,9 s. **No cumple los 2 s** |
| Windows 11 | Abrir y cerrar una capa, por Escritorio remoto | mediana de 31 ms por fotograma, peor 31 |
| Windows 11 | Actualizar de 0.1.0 a 0.1.1 con servidor y clave de prueba | se instala y se reabre sola; un paquete manipulado se rechaza; con las búsquedas apagadas no hay peticiones |
| Windows 11 | Asistente, desinstalador y «Abrir ubicación» | funcionan; al desinstalar se conservan los datos |
| macOS **emulado** (Darling, x86_64) | 86 pruebas del motor y la terminal | pasan. Quedan fuera las que Darling no admite: papelera, mover sin sobrescribir, y las que se cuelgan al combinarlas |
| Linux | Recorridos de la app compilada | 9 de 10. **El arranque no cumplió los 2 s: entre 2,2 y 4,7 s** en ocho medidas. La versión anterior tardó lo mismo ese día (2,4 y 2,7 s), así que la causa apunta al equipo |
| Linux | 87 recorridos de la interfaz con datos de ejemplo | 86 de 87. **Falla la fluidez con un millón de archivos:** la primera vez que se abre la revisión, un fotograma tarda de 117 a 150 ms en seis de seis medidas; el límite es 100. Las siguientes veces no se nota |
| Linux | Velocidad del equipo ese día | cerca de la mitad: en WebKitGTK, 28 ms por fotograma en vez de 16, con el mismo código de interfaz. Había otra máquina virtual encendida; la causa no está confirmada |
| Linux | Cobertura | `core` 96,6, `classify` 91,2, `clean` 92,0 y `dupes` 93,8 % |

Para repetirlo: `scripts/probar-windows.sh`, `scripts/recorridos-windows.sh` y `scripts/probar-macos.sh`.

## Tras el cambio de nombre (26-12-2026)

| Dónde | Qué | Resultado |
|---|---|---|
| Linux | Pruebas del código | 182 pasan. La de repartir enlaces duros fallaba una de cada cinco veces; corregida, 40 de 40. La del archivo que no para de cambiar dependía de la carga del equipo; corregida, 90 de 90 con el procesador saturado |
| Windows 11 | Pruebas del motor y la terminal | 153 pasan |
| Linux y Windows 11 | Recorridos de la app empaquetada | 9 de 10 en cada uno. **Falla el arranque:** de 3,4 a 4,3 s en Linux y 5,6 en Windows. En Windows se hizo con el mismo código y un nombre provisional, no con el definitivo |
| Linux | 88 recorridos de la interfaz con datos de ejemplo | 87 u 88 según la carga: la fluidez queda cerca del límite de 100 ms (de 50 a 100 en cinco medidas) |
| Ubuntu 24.04 limpio y Windows 11 | Instalar y desinstalar | bien |
| Ubuntu 22.04 (`.deb` y AppImage) y Fedora 43 (`.rpm`), limpios | Actualizar de 0.1.0 a 0.1.1 con clave de prueba | se instala y se reinicia sola, conserva los datos y rechaza el paquete manipulado |

## 0.1.1: borrar para siempre lo propio (26-12-2026)

| Dónde | Qué | Resultado |
|---|---|---|
| Linux y Windows 11 | Recorridos de la app empaquetada, con dos archivos propios borrados tras desbloquearlo | 11 de 12 en cada uno: desaparecen esos dos y nada más; lo que estaba en uso se desbloquea, se retira y vuelve. **Falla el arranque:** 2,2 s en Linux y de 3,0 a 5,6 en Windows; el límite es 2 |
| Windows 11 | Terminal: tres elementos propios, sin y con `--incluir-personal` | sin él no toca nada; con él los borra |
| Windows 11 | Plan simulado mayor que el tope de la papelera del disco | aparta lo que no cabe antes de empezar |
| Windows 11, app | Analizar `C:\` entero (479.000 elementos) hasta poder usar el mapa | antes 217 s; ahora 65 s la primera vez y 32 y 34 las siguientes |
| Windows 11 | Preguntar quién tiene abierto cada archivo, en ese disco | de 72 s a entre 0,4 y 0,8 |
| Windows 11, app | Un programa con ventana tiene abierto un vídeo | lo nombra, le pide que se cierre, se cierra y el vídeo queda desbloqueado |
| Windows 11 | Disco con dos accesos directos rotos | la carpeta de 9,5 GB pasa de «En uso» a «Decide tú» |
