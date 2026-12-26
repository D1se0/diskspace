# Decisiones

| # | Decisión | Motivo |
|---|---|---|
| 1 | Contrato con `ts-rs` 12, no `tauri-specta` | La versión 2 de `tauri-specta` sigue en *release candidate* |
| 2 | Tauri 2.13, no 3 | La 3 está en alfa |
| 3 | Líneas de igual fecha entre testigos | Permiten que grosor y profundidad digan la verdad a la vez |
| 4 | Testigos apoyados en una base común, el mayor junto a la regla | Al retirar capas el testigo baja; las fechas se leen mejor en el más alto |
| 5 | Grosor mínimo de 7 px; el resto va a «sedimento fino», al fondo y sin fecha | Nada desaparece sin decirlo |
| 6 | Un sedimento de archivos sueltos se abre en la lista | Partir 100.000 archivos en otro sedimento no ayuda |
| 7 | Archivo (anchura variable) y Atkinson Hyperlegible Next | Licencia OFL, incluidas en la app |
| 8 | Unidades decimales por ahora | El ajuste por sistema llega con el escaneo |
| 9 | Botones DOM transparentes sobre el Canvas | Una sola estructura para ratón, teclado y lector de pantalla |
| 10 | Datos de ejemplo en TypeScript tras la interfaz `FuenteDatos` | En la fase 2 se sustituye por Rust sin tocar la interfaz |
| 11 | Sin evidencia de uso comprobable, nunca «Listo» | «Desconocido» no equivale a seguro |
| 12 | Compilación en contenedor | Instalar WebKitGTK en el equipo actualizaba systemd y LibreOffice |
| 13 | Windows se compila con `cargo-xwin` | C: tenía 5,1 GB libres y no cabían las Build Tools. Descarga el SDK de Microsoft bajo su licencia. El CI compila en Windows nativo |
| 14 | `clippy.toml` por crate más un script | Clippy resuelve nombres reales; el script cubre excepciones y llamadas al sistema |
| 15 | La bandeja espera a que terminen de caer las capas | Si cambia la escala a la vez, el testigo parece crecer |
| 16 | Hilos propios en vez de `rayon` para el escaneo | Hacen falta pausa, cancelación y una pila compartida; `rayon` no aporta nada ahí |
| 17 | 16 hilos como máximo, el doble que procesadores | En frío, 16 hilos tardaron un tercio que 4 |
| 18 | Un archivo con varios nombres se atribuye a la carpeta más pequeña que los contiene todos | Es la única que libera el espacio al borrarse |
| 19 | No se entra en carpetas que están en la nube | Listarlas puede descargar su contenido |
| 20 | `diskspace-pruebas`, crate aparte que crea carpetas temporales | Mantiene la barrera intacta: el script impide usarla fuera de las pruebas |
| 21 | El modo rápido por MFT se aplaza | Exige el auxiliar con privilegios, que aún no existe, y el modo normal ya cumple los objetivos |
| 22 | La app sigue con datos de ejemplo hasta la fase 3 | Sin reglas ni evidencias no hay zonas ni veredictos verdaderos que mostrar |
| 23 | Tamaños según el sistema: 1024 en Windows, 1000 en macOS y Linux | Coinciden con lo que muestra cada explorador de archivos |
| 24 | Las reglas citan una frase literal de su fuente y un script comprueba que sigue ahí | Una URL sola no demuestra nada. Sin confirmar, la regla nunca da «Listo» |
| 25 | Los registros y cachés del sistema solo muestran la orden oficial | Borrarlos a mano salta las comprobaciones del propio sistema |
| 26 | Lo que contiene algo ilegible queda protegido | Podría esconder un repositorio o una clave |
| 27 | Un análisis detenido no da nada por listo | Faltan datos para comprobarlo |
| 28 | Al abrir la ficha se comprueba más, y el veredicto solo puede empeorar | Mirar Git o los procesos de cada carpeta sería lento |
| 29 | El estado de Git se lee de sus archivos, sin ejecutar `git` | La configuración de un repositorio ajeno puede lanzar programas |
| 30 | En Windows no se consulta si está abierta una carpeta de más de 4.000 archivos | Restart Manager trabaja archivo a archivo. Queda «no comprobable», nunca «Listo» |
| 31 | `diskspace-sesion`, compartida por la app y la terminal | Los dos dan la misma respuesta |
| 32 | Durante la lectura cada capa se sigue por su nombre | Los identificadores cambian mientras el árbol crece |
| 33 | La bandeja se puede llenar, pero no hay botón de borrar | Solo lectura hasta que termine la fase 4 |
| 34 | Papelera propia en Linux; `trash` solo en Windows | La crate no permite anotar el destino antes de mover ni reservar el nombre, y sin eso un cierre dejaría cosas sin localizar |
| 35 | El plan guarda identidad y huella de todo el contenido; si algo cambia, se omite | Revisar una cosa y borrar otra es el peor fallo posible |
| 36 | El registro se escribe antes de cada paso, en SQLite, y se concilia al abrir | Tras un cierre se sabe dónde está cada archivo |
| 37 | Un registro dañado se aparta sin tocarlo y se empieza otro | Podría recuperarse a mano |
| 38 | Lo que no se ve no se guarda como perdido ni como borrado | Su disco puede volver, incluso con otro número de volumen. En ese caso queda pendiente |
| 39 | El borrado definitivo solo elimina lo inventariado | Lo que aparezca después se queda, y se dice que ha quedado a medias |
| 40 | Las herramientas oficiales solo se muestran, y su contenido nunca es «Listo» | Ejecutarlas exige más permisos y no se puede deshacer |
| 41 | 2.000 capas por plan en la app y 5.000 en el motor | Más no se puede revisar de verdad |
| 42 | Un cerrojo impide que dos ventanas limpien a la vez | El sistema lo suelta aunque la app muera |
| 43 | «Vaciar» solo borra lo que envió Diskspace | El resto de la papelera no es suyo |
| 44 | El borrado definitivo pide mantener pulsado 1,5 s; con teclado, Intro dos veces | Mantener una tecla no funciona bien con lectores de pantalla |
| 45 | Los identificadores de las capas no cambian al limpiar, y el árbol se corrige sin releer el disco | El mapa se actualiza al momento y conserva la selección |
| 46 | `DISKSPACE_DATOS` cambia la carpeta del registro | Pruebas aisladas y versión portátil |
| 47 | «Necesito 20 GB» agota cada grado antes de pasar al siguiente: primero lo listo y después lo regenerable por coste (nada, descarga, trabajo, mucho). Dentro del último grado quita lo que sobra | Es explicable y siempre da lo mismo. Lo personal no entra nunca |
| 48 | En una búsqueda, las carpetas solo salen si se piden por nombre o con `tipo:carpeta` | Con `tamaño:>1GB` saldrían todas las que contienen a otras |
| 49 | Un filtro que no se entiende no se aplica, y se dice | Mejor enseñar de más que esconder sin explicación |
| 50 | Los duplicados se buscan desde 1 MB y fuera de repositorios, paquetes, carpetas ocultas y datos de aplicaciones | Ahí las copias suelen hacer falta |
| 51 | La copia que se queda se compara byte a byte justo antes de mover la otra, y otra vez antes de vaciarla | Entre la búsqueda y el borrado puede cambiar |
| 52 | No se marca ninguna copia de antemano; la que se sugiere conservar va primera | Decide la persona |
| 53 | Lo ignorado no se propone ni entra con su grupo, pero se puede elegir a mano | Ignorar no es proteger |
| 54 | De cada análisis se guardan los tamaños mayores, no los nombres de todo. Quedan los 4 últimos y uno por día hasta 30, y se pueden borrar | Basta para comparar y ocupa poco |
| 55 | El informe oculta por defecto rutas y nombres elegidos por la persona | Es lo prudente si se va a enseñar |
| 56 | «Abrir ubicación» usa `tauri-plugin-opener` solo desde Rust y por identificador. La interfaz no tiene ese permiso | Trae `zvariant_derive`, que figura sin mantenimiento pero sin fallo conocido |
| 57 | Las secciones son una fila de texto bajo la barra | Todas a la vista, sin panel lateral ni menú oculto |
| 58 | A la hora, el resultado se da por viejo y se ofrece repetirlo. La hora mostrada es la de la lectura del disco | Una limpieza actualiza el árbol, pero no relee el disco |
| 59 | `diskspace plan --free` termina con código 1 si no llega a la cantidad | Un script puede saberlo sin leer el texto |
| 60 | Tema, idioma y tamaño del texto van en un menú «Ajustes» de la barra | Son pocos y no justifican otra pantalla |
| 61 | El tamaño del texto (100 a 200 %) amplía la vista web entera | Nada se queda sin crecer, y el mapa sigue nítido |
| 62 | Si no cabe a lo ancho, la app pasa a una sola columna con desplazamiento | Al 200 % en una ventana pequeña todo sigue accesible |
| 63 | El mapa es un árbol para los lectores de pantalla, y en la lista el foco recorre filas | Es su estructura real: capas que se abren |
| 64 | Si un cambio de pantalla deja el foco sin sitio, va al título de lo nuevo | Orca solo leía el resultado cuando era un título con descripción |
| 65 | Sin tarjeta gráfica real, en Linux se desactiva el camino DMABUF de WebKitGTK | El peor fotograma bajó de 120–160 ms a unos 25 ms |
| 66 | La app compilada se recorre por WebDriver, en un contenedor sin red | Prueba el motor real sin tocar este equipo |
| 67 | El rendimiento se compara con la versión anterior en la misma máquina. Una caída de más del 10 % avisa y no bloquea | Los equipos del CI varían demasiado para bloquear |
| 68 | El desglose se pliega por debajo de 780 px de alto | Con 700, el titular pisaba el mapa a 1280×720 |
| 69 | A 2560×1440 la letra de listas y paneles no crece sola | Quien la quiera mayor tiene el ajuste de tamaño |
| 70 | Actualizador oficial de Tauri, usado solo desde Rust | La interfaz no elige direcciones ni archivos |
| 71 | La dirección y la clave pública se fijan al compilar. Sin ellas, la app no enseña nada de actualizaciones | Un botón que no puede funcionar sobra |
| 72 | Buscar versiones está activado y se hace como mucho una vez al día; instalar siempre lo decide la persona | Los fallos de seguridad llegan a tiempo y sin sorpresas |
| 73 | Si buscar falla al abrir, no se avisa; si se ha pedido a mano, sí | Estar sin conexión no es un problema de Diskspace |
| 74 | Los paquetes de Linux se compilan en Ubuntu 22.04 | Hechos en un sistema más nuevo no arrancarían en los anteriores |
| 75 | Desinstalar no toca los datos. En Windows hay una casilla para borrarlos; en Linux y macOS se explica dónde están | Ahí está lo necesario para devolver archivos de la papelera |
| 76 | NSIS y no MSI; se instala para el usuario actual | No pide permisos de administrador |
| 77 | La terminal va en un archivo aparte | Quien quiere la app no la necesita, y al revés |
| 78 | Publicar crea un borrador y las acciones van fijadas por su huella, sin caché | Nada llega a nadie sin que una persona lo mire |
| 79 | Sin Flatpak por ahora | Su aislamiento oculta procesos y carpetas: enseñaría menos y casi nada saldría como listo. Detalle en [PUBLICAR](PUBLICAR.md) |
| 80 | Licencia doble MIT y Apache 2.0, provisional | Es la habitual en Rust. Se puede cambiar antes de publicar |
| 81 | En FAT y exFAT de Windows se dice que no hay papelera | Un archivo cambia de número al moverlo: no se podría prometer su vuelta. Sigue el borrado definitivo, con su confirmación |
| 82 | Lo que el sistema no identifica no se mueve ni se borra | Sin identidad no se puede comprobar que siga siendo lo revisado |
| 83 | macOS se prueba con `zig` y Darling mientras no haya un Mac | Encuentra fallos reales, pero no sustituye a un Mac: los resultados se publican como «emulado» |
| 84 | La ventana de Windows se prueba por el puerto de depuración de WebView2, solo durante la prueba | Se recorre la app ya instalada, sin compilar una versión especial. El puerto escucha en local y lo abre una variable de entorno |
| 85 | El proyecto se llama Diskspace | Lo eligió su autor: dice de qué va sin explicaciones. Es un nombre común: ya lo usan otros proyectos de GitHub, una app de la App Store y paquetes de crates.io, npm y PyPI, así que ahí no se podría publicar con él |
| 86 | Un archivo con varios nombres cuenta siempre en el primero por ruta | Antes dependía de qué carpeta se leía primero: dos análisis iguales podían repartir distinto los tamaños y «Qué ha crecido» enseñaría cambios falsos |
| 87 | La web vive en `web/`, en el mismo repositorio | Lo pidió su autor. Lee las reglas y los documentos directamente, sin copias que se queden viejas |
| 88 | La versión se publica sola si los paquetes se instalan y se abren en Linux y Windows | Sustituye al borrador revisado a mano. Quien quiera revisarla puede exigir su aprobación en el entorno |
| 89 | Las descargas no incluyen macOS | Nadie ha ejecutado la app en un Mac. Se activa con una variable cuando se pruebe |
| 90 | Los flujos de GitHub se ensayan antes en local | `ensayar-ci.sh` lee los pasos del propio flujo: no hay dos versiones que mantener. Encontró tres fallos que los contenedores habituales tapaban |
| 91 | Un enlace se compara también con su destino real en Windows | Podía nombrarlo en corto o con otras mayúsculas, y la carpeta enlazada salía como «Listo» |
| 92 | El contenido propio se puede borrar para siempre en grupo, si la persona lo desbloquea | Lo pidió su autor: con la papelera llena no había salida. El permiso se pide en cada operación, después de los riesgos, y lo exige el motor. No abre lo protegido ni lo que está en uso |
| 93 | Lo que no cabe en la papelera de Windows se sabe al preparar el plan | Se cuenta lo que ya hay en ella y lo anterior del plan: si no, Windows podría hacer sitio borrando lo antiguo, que se prometió poder devolver |
| 94 | La persona puede quitar el bloqueo «En uso» de una capa, hasta el próximo análisis | Sin salida, un acceso directo olvidado inmovilizaba un disco. Pasa a «Decide tú», nunca a «Listo». Lo protegido no se desbloquea, y lo abierto exige cerrarlo |
| 95 | A un programa se le pide que se cierre como al pulsar su X; no se fuerza, y solo en Windows | Forzarlo perdería trabajo sin guardar. En Linux la señal equivalente no pregunta: se dice quién es y lo cierra la persona |
| 96 | Una mención bloquea lo que menciona y las carpetas que lo contienen, no a sus vecinos; si ya no existe, no cuenta | Dos accesos directos rotos bloqueaban 9,5 GB de vídeos. En lo que reconoce una regla sigue bloqueando el conjunto |
| 97 | Al analizar, solo se pregunta quién tiene abierto lo que se va a proponer como «Listo» | En Windows esa pregunta ocupaba 72 de los 84 s de un disco entero, con el mapa a la vista sin responder. Lo demás se mira al abrir su ficha, y todo se repite antes de retirarlo. Se probaron y descartaron la consulta directa por archivo (269 s) y repartirla en hilos (81 y 69 s) |
| 98 | Mientras analiza, Diskspace pide a Windows que no lo frene en segundo plano | Leer un disco de 479.000 elementos tardaba 74 s sin estar delante y de 32 a 35 sin el freno, con el disco ya en memoria. Al terminar vuelve a decidir el sistema |
| 99 | GitHub no compila, prueba ni publica para macOS | Sin un Mac no se puede dar por bueno, y sus máquinas dejaban el CI sin terminar. El código se conserva y se sigue probando en local con Darling |
