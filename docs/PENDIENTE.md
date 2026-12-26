# Pendiente y sin verificar

**Diskspace no cumple del todo la definición de terminado:** está probado en Linux y en Windows 11 x64, con las salvedades de abajo. **El soporte de macOS es teórico: no se ha probado en un Mac.** Solo se ha ejecutado parte del motor, en un emulador.

| Punto | Linux | Windows 11 x64 | macOS (teórico) |
|---|---|---|---|
| Las cinco preguntas tienen respuesta en cada elemento | sí | sí | sin verificar |
| Ninguna prueba borra algo protegido o distinto de lo revisado | sí | sí | en parte, emulado |
| Se distingue «movido a la papelera» de «espacio liberado» | sí | sí | sin verificar |
| Todo lo enviado a la papelera se puede devolver | sí | sí, en NTFS | sin verificar |
| El mapa y la lista permiten lo mismo | sí | mismo código; la lista se ha usado poco | sin verificar |
| Matriz visual completa y revisada | sí | solo las pantallas de los recorridos | sin verificar |
| Teclado y accesibilidad | teclado y axe sí; Orca, en parte | falta NVDA | falta VoiceOver |
| Rendimiento medido y publicado | sí; el arranque y la primera revisión no siempre cumplen | sí; el arranque no cumple | sin medir |
| Ninguna conexión aparte de las actualizaciones | sí | sí, 8 s con la app abierta | sin verificar |
| Instalar, actualizar y desinstalar | sí, en contenedores limpios | sí, en un equipo que no estaba limpio | sin verificar |

## General

- **macOS: sin verificar en un Mac.** El motor y la terminal enlazan, y sus pruebas pasan en Darling, un emulador, salvo lo que Darling no sabe hacer ([MEDIDAS](MEDIDAS.md)). El CI compila y prueba en macOS, pero eso no equivale a usar la app. La puerta de la fase 0 queda abierta en este punto.
- **CI:** los límites de velocidad solo avisan en GitHub, porque sus equipos son compartidos. En local siguen siendo estrictos. Los pasos se ensayan antes con `scripts/ensayar-ci.sh`, salvo los de Windows y macOS.
- **NVDA y VoiceOver: sin probar.** Con Orca se han recorrido el mapa, la ficha, el plan, mover y deshacer. En la lista lee la tabla y las cabeceras, pero no se ha confirmado que lea el contenido de cada fila.
- **Fluidez en WKWebView y con tarjeta gráfica real: sin medir.** En Windows se midió por Escritorio remoto, a unos 32 fotogramas por segundo: no dice cómo irá en un equipo normal.
- La matriz completa de capturas es de Chromium. En WebKitGTK y WebView2 se revisan las pantallas de los recorridos reales. En Windows no se ha probado con la escala de pantalla a más del 100 %. El texto al 200 % se comprobó allí por medidas, sin verlo entero en pantalla.
- **Arranque: el objetivo de 2 s no se cumple siempre.** En el mismo equipo Linux ha dado de 1,4 a 4,7 s según el día. En la máquina virtual de Windows, de 3 a 5,6 s, y una vez 13,9: la mayor parte se va antes de que la página empiece a cargar. Falta confirmar la causa y medir en un equipo real recién encendido.
- **Primera apertura de la revisión: a veces pasa de 100 ms.** Antes medía de 50 a 67 ms; el 26-12-2026, con el equipo más lento, de 117 a 150, y horas después, entre 50 y 100. Es sobre todo el estreno de las letras de esa pantalla. Preparar las letras antes solo ganaba unos 20 ms.
- El aviso de rendimiento del CI solo salta en propuestas de cambio (*pull requests*): sin ejecutar allí.

## Publicación

- **Windows x64:** el asistente, la actualización firmada y el desinstalador funcionan, y se rechaza un paquete manipulado. La casilla de borrar datos viene sin marcar; marcarla está sin probar. Sin marcarla queda la clave `HKCU\Software\Diskspace`, igual que los datos. **ARM64: sin ejecutar.** El cliente de pruebas no era una máquina limpia.
- **macOS: sin paquetes.** El DMG universal, la firma y la notarización solo están escritos en el flujo.
- **Firma: preparada, sin certificados.** Las pruebas usan una clave desechable. No se ha firmado nada con Authenticode ni con Developer ID.
- **Actualizaciones: sin activar en la 0.1.0.** Falta guardar la clave de firma. Probadas en Linux y Windows contra un servidor https de prueba. En Windows no se ha repetido con el nombre definitivo.
- **Contraseña al actualizar `.deb` y `.rpm`:** en la prueba el permiso se daba solo. La ventana del sistema que la pide está sin verificar.
- Los sistemas Linux limpios eran contenedores: sin escritorio completo ni tarjeta gráfica. El icono y la entrada del menú no se han visto en un escritorio real.
- Linux ARM64: sin paquetes.
- Flatpak: evaluado y descartado por ahora ([motivo](PUBLICAR.md#flatpak)).
- El aviso privado de fallos que menciona [SEGURIDAD](SEGURIDAD.md) hay que activarlo al crear el repositorio.

## Escaneo

- **Modo rápido por MFT: sin hacer** (decisión 21).
- **Archivos en la nube: sin verificar** con OneDrive o iCloud reales. Los atributos se comprueban, pero no había ningún archivo así para probarlo.
- **ReFS, ZFS y unidades de red: sin verificar.** En FAT y exFAT de Windows no se reconocen enlaces duros (no existen allí) y el tamaño en disco es el lógico.
- **Instantáneas:** se avisa si el sistema de archivos las admite, sin comprobar si hay alguna.
- La prueba de enlaces simbólicos se ejecutó en Windows con un usuario administrador.
- Prueba sin administrador en Windows: hecha con `runas /trustlevel`, que retira el grupo pero conserva el nivel de integridad alto. Falta un usuario estándar de verdad.
- En Linux, una ruta de más de 4.096 bytes no se lee y aparece como problema.
- Una unidad de red que no responde puede retrasar la cancelación si está dentro de la raíz pedida.

## Reglas y evidencias

- **Procesos en macOS: sin hacer.** Todo queda «no comprobable», así que allí nada sale como «Listo».
- **Adobe:** su web rechaza la comprobación automática. La regla está sin verificar y no propone nada. Otras rutas sin confirmar están igual (`verified = false`).
- Los paquetes RPM no se consultan. Tampoco las bibliotecas dinámicas ni las tareas programadas de otros usuarios. La ficha enumera lo que sí se ha mirado.
- Archivos sincronizados: la regla está probada, pero no con OneDrive o iCloud reales.
- La pausa del análisis y la parada de una limpieza en la app real se han probado solo en Linux.
- Fuzzing: hay pruebas con entradas aleatorias en el lector de reglas y casos rotos fijos en el de Git. Falta `cargo-fuzz` para las reglas y las consultas. El lector de MFT no existe todavía.

## Limpieza

- **Windows: motor verificado** en un disco virtual NTFS: papelera, restauración, borrado, archivos abiertos y cierres forzados. Desde la ventana se ha movido, deshecho y borrado para siempre.
- **Windows con FAT y exFAT:** Diskspace dice que no hay papelera y solo ofrece el borrado definitivo (decisión 81).
- **macOS: mover a la papelera y restaurar, sin verificar.** Darling no tiene esas funciones. El borrado definitivo pasa allí su prueba.
- Las herramientas oficiales (`brew cleanup`, `apt-get clean`…) solo se muestran; Diskspace no las ejecuta.
- La desconexión se ha probado desmontando el disco entre pasos y simulando cada paso a medias. Falta desenchufar una unidad USB física en pleno borrado.
- Btrfs puede cambiar el número de un volumen al reiniciar. Si además se interrumpió un borrado que ya había terminado, seguirá como «su disco no está conectado».
- Corte de luz real: sin probar.

## Producto

- **Windows:** duplicados, comparación, ignorados e informe pasan sus pruebas y se han usado desde la ventana. «Abrir ubicación» abre el Explorador con el elemento seleccionado.
- **macOS: sin verificar en un Mac.** La app no se ha compilado para macOS.
- **«Abrir ubicación» en Linux:** la petición al sistema sale con la ruta correcta, pero el contenedor no tenía explorador de archivos. Sin verificar con uno real.
- **Clones (APFS, Btrfs, ReFS):** se avisa si el disco los admite, sin comprobar si dos copias comparten datos.
- **Disco desconectado durante el análisis:** la pantalla está probada con datos de ejemplo. Falta desenchufar uno de verdad a mitad de lectura.
- En Windows, los recorridos de la app compilada se lanzan a mano (`scripts/recorridos-windows.sh`), no en el CI.
