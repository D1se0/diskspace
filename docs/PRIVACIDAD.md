# Privacidad

**Todo se procesa en tu equipo.** No hay cuentas, telemetría, anuncios ni informes de fallos automáticos.

## La única conexión

Si la versión instalada admite actualizaciones, Diskspace pregunta como mucho una vez al día si hay una nueva. Descarga un archivo público, igual para todo el mundo. La petición no lleva tu versión, tu nombre ni nada sobre tu disco. Como en cualquier descarga, el servidor ve tu dirección IP.

Se desactiva en **Ajustes, Buscar versiones nuevas al abrir**. Desde entonces no hay ninguna conexión, salvo que pulses «Buscar ahora». La terminal nunca se conecta.

## Qué se guarda y dónde

| Sistema | Carpeta |
|---|---|
| Linux | `~/.local/share/app.diskspace.desktop` |
| Windows | `%LOCALAPPDATA%\app.diskspace.desktop` |
| macOS | `~/Library/Application Support/app.diskspace.desktop` |

| Dato | Para qué | Cómo se quita |
|---|---|---|
| Historial: rutas, tamaños y motivo de lo que retiraste | Poder devolverlo | Borrando la carpeta |
| Tamaños de los elementos mayores de cada análisis, con su nombre | Decir qué ha crecido | «Borrar los análisis guardados» en «Qué ha crecido» |
| Lo que pediste no sugerir | Respetarlo | «Volver a sugerir» en «Ignorados» |
| Tema, idioma, tamaño del texto y fecha de la última búsqueda de versión | Recordar tus ajustes | Borrando la carpeta |

Estos datos contienen nombres de archivos tuyos. En Linux y macOS la carpeta se crea para que solo la lea tu usuario. Diskspace no escribe otros registros.

Antes de borrar la carpeta, vacía o recupera lo que Diskspace tenga en la papelera: sin historial no sabrá devolverlo, aunque podrás hacerlo desde la papelera del sistema.

## Qué lee

Nombres, tamaños y fechas. Abre el contenido solo en estos casos:

- **Quién usa cada cosa**: servicios, programas de inicio, menús, tareas programadas, archivos de arranque de tu terminal (como `.bashrc`) y listas de paquetes instalados. Busca si mencionan una ruta y no guarda su contenido.
- **Duplicados**, cuando los pides: compara archivos del mismo tamaño.
- **Proyectos**: algunos archivos de Git, para saber si tu trabajo está guardado en otro sitio.
- **Una carpeta que vas a retirar**: toma identidad, tamaño y fecha de cada archivo; si es un duplicado, además lo vuelve a comparar.

Los archivos que solo están en la nube no se abren ni se descargan.

## Informes

Se guardan en tu carpeta de descargas y no se envían a ninguna parte. Por defecto ocultan rutas y nombres.
