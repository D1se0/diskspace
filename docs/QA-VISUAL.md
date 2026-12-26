# Revisión visual, fase 1

99 capturas por ronda: `cd apps/desktop && npm run build && npm run capturas -- <carpeta>`. Las rondas 1 a 3 se miraron por muestreo ampliado; la 4, completa en hojas de contacto. La revisión final de tres rondas corresponde a la fase 6.

| Ronda | Defecto | Causa | Corrección |
|---|---|---|---|
| 1 | Rendijas blancas entre capas | Borde superior irregular sobre inferior liso | La capa se prolonga bajo la siguiente |
| 1 | Palabras partidas y «Vídeos…» | Columna estrecha | Letra condensada, testigo más fino, recorte por carácter |
| 1 | El aviso tapaba testigos | Posición fija | Pasa a la zona del titular |
| 1 | Cabecera de lista desalineada | No contaba la barra de desplazamiento | Se mide |
| 1 | 1 px de desbordamiento | Texto oculto al final | Se ancla arriba |
| 2 | Alto contraste no distinguía Mapa y Lista | Fondo anulado por el sistema | Color `Highlight` |
| 2 | Todo pequeño a 2560 | Tamaños fijos | Escala propia en mapa y titular |
| 2 | Bandeja sin cierre en ventana estrecha | Faltaba el control | Botón y resumen flotante |
| 2 | Leyenda abierta por el final | Foco en el botón | Foco en el título |
| 3 | El asentamiento se interrumpía y los testigos crecían | Cambio de ancho y escala simultáneo | Dos movimientos separados |
| 3 | Foco perdido al volver; ficha sin desplazamiento por teclado | Elementos retirados del DOM | Foco restaurado; región enfocable |
| 4 | Nombres recortados en la lista a 960 px | Umbral de columnas bajo | Umbral de 1040 px |

Daltonismo simulado (protanopia, deuteranopia y tritanopia): las texturas distinguen los veredictos sin ayuda del color. Animaciones revisadas por fotogramas al abrir y al asentar.

# Fase 3

128 capturas por ronda, más la app real en WebKitGTK con un equipo sintético y con el disco de desarrollo montado en solo lectura.

| Ronda | Defecto | Causa | Corrección |
|---|---|---|---|
| 1 | «Pausar» y «Detener» no respondían | El mapa recibía los clics | El contenido del titular vuelve a recibir el puntero |
| 1 | La lista de ubicaciones ilegibles aplastaba el mapa | Ocupaba sitio en el titular | Flota encima |
| 1 | «Leyendo el disco 403 GB» se leía pegado; `/` como nombre | Texto | Dos puntos; «Disco del sistema» |
| 2 | Los botones cambiaban de sitio al aparecer testigos | El titular se alineaba con las columnas | Posición fija durante la lectura |
| 2 | Barra de desplazamiento junto al título de la ficha (WebKitGTK) | Altura de línea justa | Más margen |
| 3 | Elección pequeña a 2560 px | Tamaños fijos | Escala propia |

# Fase 4

Unas 218 capturas en la matriz completa, vistas en hojas de contacto, y la app real en WebKitGTK con una carpeta personal sintética (`capturas/linux_*`).

| Ronda | Defecto | Causa | Corrección |
|---|---|---|---|
| 1 | Los botones del resultado no respondían | Regla de estilo limitada a hijos directos | Alcance corregido |
| 1 | Muestras grises en el plan y el historial | Faltaba la categoría en el contrato | Añadida |
| 1 | «Aún no he tocado nada» con la operación en marcha | Texto fijo | Se oculta al empezar |
| 1 | Motivo «herramienta» repetido | Se escribía en dos sitios | Uno solo |
| 1 | El anillo de foco tapaba la ayuda | Margen escaso | Más margen |
| 1 | Todo el renglón tachado al quitar un elemento | Estilo en la fila | Solo el nombre |
| 2 | A 900×600 el resultado tapaba el mapa | Demasiado contenido | Se pliega el desglose |
| 2 | La barra superior ocupaba cuatro líneas | Se partía | No se parte |
| 2 | Un botón desactivado parecía activo | Sin estilo propio | Estilo propio |
| 2 | Línea suelta en el historial vacío; resultado pequeño a 2560 px | Borde fijo y tamaños fijos | Condicional; escala propia |
| 3 | «Borrado en parte. Diskspace se cerró antes de tocarlo» (app real) | Un texto para dos casos | «…antes de terminar» |
| 3 | En el historial, una operación deshecha no lo decía sin abrirla (app real) | Faltaba en el resumen | Añadido |

## Fase 5

Revisadas en hojas de contacto las capturas de las secciones nuevas en cinco ventanas, dos temas, alto contraste, 200 % y tres idiomas. En `docs/capturas` queda una muestra.

| Ronda | Defecto | Causa | Corrección |
|---|---|---|---|
| 1 | El rótulo «Lo que pides» pisaba el testigo | Márgenes que se fundían | Espacio propio |
| 1 | El desplegable decía «Lo escrito: >100MB» con una opción conocida | Comparaba mayúsculas | Compara sin ellas |
| 1 | «Retirar» tachado parecía «no retirar» | Tachado ambiguo | «Se retira» y «Se queda» |
| 1 | Renglones desalineados en duplicados | Motivo demasiado largo | «Se queda: es la última» |
| 1 | Los títulos con aviso no contaban como títulos para un lector de pantalla | `role="status"` en el propio título | En el contenedor |
| 2 | «Este resultado es de hoy» no decía nada | Antigüedad en días | Fecha y hora |
| 2 | El plan llamaba «único» a un duplicado comprobado | Se agrupaba por veredicto | Grupo «Duplicados comprobados» |
| 2 | En alto contraste no se distinguía la cantidad elegida | Bordes forzados | Contorno en la elegida |
| 2 | Filtros en dos filas y textos cortados a 900 px | Anchos fijos | Anchos propios |
| 3 | Tras limpiar, «Analizado» cambiaba de hora (app real) | Usaba el reloj de las antigüedades | Hora de la lectura |
| 3 | Si no se abría el explorador, el aviso hablaba de archivos movidos (app real) | Aviso de limpieza reutilizado | Mensaje propio junto a la ruta |

## Fase 6

Cuatro rondas de 534 capturas cada una: todas las pantallas y estados, cinco ventanas, 100, 150 y 200 %, claro, oscuro y alto contraste, y tres idiomas. Se miraron en hojas de contacto. En cada ronda se volvieron a mirar solo las que habían cambiado algún píxel. **La cuarta no encontró defectos.**

| Ronda | Defecto | Causa | Corrección |
|---|---|---|---|
| Previa | Al 200 % los paneles se pisaban y no había forma de agrandar el texto | Diseño pensado para una pantalla ancha | Una columna y ajuste de tamaño ([captura](capturas/linux_texto_200.png)) |
| Previa | El mapa daba tirones en WebKitGTK | Copia de imagen sin tarjeta gráfica | Otro camino de dibujo |
| 1 | El titular pisaba el mapa a 1280×720 ([captura](capturas/f6_titular.png)) | Se plegaba demasiado tarde | Se pliega antes; prueba con 4 estados y 88 tamaños |
| 1 | «Entendido» quedaba fuera de la vista a 900×600 ([captura](capturas/f6_leyenda.png)) | Leyenda más alta que la ventana | Botón siempre visible |
| 1 | El anillo de foco cruzaba la fecha | Fecha pegada al testigo | Más separación |
| 1 | Cabeceras de la lista pegadas, y 5 px de desborde a 450 px | Columnas justas | Anchos propios y dos líneas ([captura](capturas/f6_lista.png)) |
| 1 | Botones con el texto partido o fuera del borde | No saltaban de línea enteros | Saltan enteros |
| 1 | El globo de ayuda seguía en pantalla al cambiar el tamaño o abrir una capa | No se retiraba | Se retira |
| 1 | Palabras partidas en los rótulos con el panel abierto | Letra ancha | Letra estrecha en ese caso |
| 1 | En alto contraste, enlaces azules y casilla desactivada casi invisible | Colores del sistema | Color de texto y borde discontinuo |
| 2 | La lista de ubicaciones tapaba a medias el botón principal ([captura](capturas/f6_ubicaciones.png)) | Flotaba sobre el desglose | El desglose se oculta mientras está abierta |
| 2 | El contenido de la leyenda parecía cortado sobre el botón | Faltaba un borde | Línea de separación |
| 3 | «Ocupa en disco» se partía en dos líneas a 900 px con sitio de sobra | Columna estrecha | 12 px más |
| 3 | El segundo «Deshacer» no se anunciaba a un lector de pantalla (app real) | El texto del aviso no cambiaba | Se vacía al empezar cada operación |

También se revisaron las animaciones por fotogramas y el [daltonismo simulado](capturas/f6_daltonismo.png): las texturas distinguen los veredictos sin el color.

## Fase 7

591 capturas de todas las pantallas, con las nuevas: aviso, novedades, descarga, firma rechazada y versión en Ajustes. Se miraron las 193 que habían cambiado. **La última ronda no encontró defectos.**

| Defecto | Causa | Corrección |
|---|---|---|
| Las novedades tapaban medio titular | Flotaban sobre el mapa | Se abren dentro del aviso ([captura](capturas/f7_novedades.png)) |
| El motivo del fallo se pegaba al título | Misma línea | Línea propia |
| La respuesta de «Buscar ahora» quedaba fuera de la vista | Menú más alto que la ventana | Se desplaza hasta ella ([captura](capturas/f7_ajustes.png)) |
| A 900×600, con aviso, un botón pisaba el mapa | Menos alto disponible | El desglose se pliega; prueba propia |

El aviso también se vio en la app real, en Fedora 43.

## Windows 11

App instalada, con WebView2 159, por Escritorio remoto a 1440×900. Se miraron la elección, la lista, la ficha, la leyenda, el aviso de versión nueva, el mapa, la revisión y el resultado, más el asistente y el desinstalador. **Sin defectos nuevos.** No se hizo allí la matriz completa de tamaños, temas e idiomas.

## Cambio de nombre

El 26-12-2026 el proyecto pasó a llamarse Diskspace. Se repitió la matriz completa: 591 capturas, ninguna desborda. A 450×300 en español la marca ocupa ahora una línea propia. Todas las capturas publicadas son posteriores al cambio; se retiraron las que enseñaban defectos ya corregidos y las de Windows, que llevaban otro nombre.
