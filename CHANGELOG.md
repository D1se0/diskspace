# Cambios

Este proyecto sigue [SemVer](https://semver.org/lang/es/). La sección de cada versión se usa como notas de la actualización.

## 0.1.1

- Puedes borrar para siempre varios archivos tuyos a la vez: al revisar, lee los riesgos y desbloquéalo. Vale solo para esa operación. En la terminal: `--incluir-personal`.
- Lo que está en uso se puede desbloquear desde su ficha, tras leer qué puede dejar de funcionar. Si un programa lo tiene abierto, dice cuál; en Windows puede pedirle que se cierre.
- Un acceso directo que apunta a algo que ya no existe no bloquea nada, y lo que está en uso no bloquea a las carpetas vecinas.
- Al añadir algo a la bandeja desde su ficha, el botón para seguir aparece ahí mismo.
- En Windows, analizar un disco grande ya no se queda minutos comprobando con el mapa sin responder: de 217 a entre 34 y 65 segundos en el disco de prueba.
- En Windows, avisa antes de empezar si algo no cabe en la papelera de su disco.
- En Windows, una carpeta con un enlace que la nombra en formato corto ya no puede salir como «Listo».

## 0.1.0

- Análisis del disco con mapa y lista: qué es cada cosa, desde cuándo está y si se puede retirar.
- Mover a la papelera, deshacer y borrar para siempre, con historial.
- Propuesta para reunir una cantidad concreta, búsqueda, duplicados, proyectos, comparación entre análisis e informe.
- Terminal `diskspace` con las mismas funciones.
- Actualizaciones firmadas y opcionales.
- Probada en Linux y Windows 11. En macOS es teórica: no se ha ejecutado en un Mac, así que no la uses allí todavía.
