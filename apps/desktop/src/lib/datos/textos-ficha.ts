import type { Textos } from '../contrato/Textos'

export type Clase = keyof typeof FICHAS
type Cuatro = { que: Textos; de: Textos; si: Textos; rec: Textos }
const t = (es: string, en: string): Textos => ({ es, en })

const PERSONAL_SI = t('Perderías este contenido. Diskspace no puede saber cuánto vale para ti.', 'You would lose this content. Diskspace cannot know what it is worth to you.')
const SIN_COPIA = t('Solo desde la papelera o desde una copia de seguridad tuya. No he encontrado otra copia en este disco.', 'Only from the trash or from a backup of yours. I found no other copy on this disk.')
const NO_APLICA = t('No aplica: Diskspace no lo borra.', 'Not applicable: Diskspace does not delete it.')

/** Las respuestas a las cinco preguntas, por clase de contenido. */
export const FICHAS = {
  cachePaquetes: {
    que: t('Copias de paquetes que el gestor ya descargó, guardadas para no volver a pedirlas.', 'Packages your package manager already downloaded, kept to avoid fetching them again.'),
    de: t('Lo crean npm y pnpm al instalar dependencias.', 'Created by npm and pnpm when installing dependencies.'),
    si: t('La próxima instalación descargará de nuevo lo que necesite. Tus proyectos no se tocan.', 'The next install will download what it needs again. Your projects are not touched.'),
    rec: t('Se rehace solo, con conexión a internet.', 'It rebuilds itself when you are online.'),
  },
  dependencias: {
    que: t('Bibliotecas descargadas para que funcionen tus proyectos de Node.', 'Libraries downloaded so your Node projects can run.'),
    de: t('Las instaló npm o pnpm. Las usa cada proyecto que las contiene.', 'Installed by npm or pnpm. Used by the project that contains them.'),
    si: t('Esos proyectos no arrancarán hasta que reinstales. Tu código no se toca.', 'Those projects will not start until you reinstall. Your code is not touched.'),
    rec: t('Ejecuta «npm ci» en cada proyecto. Necesita conexión y unos minutos.', 'Run “npm ci” in each project. It needs a connection and a few minutes.'),
  },
  compilacion: {
    que: t('Archivos que Cargo genera al compilar tus proyectos de Rust.', 'Files Cargo generates when it builds your Rust projects.'),
    de: t('Los crea Cargo. Solo los usa la compilación.', 'Created by Cargo. Used only by the build.'),
    si: t('La próxima compilación tardará más. Tu código fuente no se toca.', 'The next build will take longer. Your source code is not touched.'),
    rec: t('Ejecuta «cargo build» en la carpeta del proyecto.', 'Run “cargo build” in the project folder.'),
  },
  contenedores: {
    que: t('Imágenes de contenedor descargadas o construidas en este equipo.', 'Container images downloaded or built on this computer.'),
    de: t('Las gestiona Docker.', 'Managed by Docker.'),
    si: t('Los contenedores que dependan de ellas tendrán que descargarlas o construirlas otra vez.', 'Containers that rely on them will have to download or build them again.'),
    rec: t('Con «docker pull» o reconstruyendo. Las imágenes locales sin Dockerfile no se recuperan.', 'With “docker pull” or a rebuild. Local images without a Dockerfile cannot be recovered.'),
  },
  volumenes: {
    que: t('Datos que tus contenedores guardan fuera de la imagen, por ejemplo bases de datos.', 'Data your containers keep outside the image, such as databases.'),
    de: t('Los crea Docker para tus contenedores.', 'Created by Docker for your containers.'),
    si: t('Se pierden esos datos. No se vuelven a generar.', 'That data is lost. It is not generated again.'), rec: SIN_COPIA,
  },
  emuladores: {
    que: t('Teléfonos Android virtuales y sus imágenes de sistema.', 'Virtual Android phones and their system images.'),
    de: t('Los creó Android Studio.', 'Created by Android Studio.'),
    si: t('Tendrás que crear de nuevo los emuladores. Se pierde lo instalado dentro.', 'You will have to create the emulators again. Anything installed inside them is lost.'),
    rec: t('Desde el gestor de dispositivos de Android Studio, con una descarga grande.', 'From the Android Studio device manager, with a large download.'),
  },
  modelos: {
    que: t('Pesos de modelos de IA para ejecutarlos en local.', 'AI model weights for running them locally.'),
    de: t('Los descargó Ollama.', 'Downloaded by Ollama.'),
    si: t('No podrás usar esos modelos hasta volver a descargarlos.', 'You cannot use those models until you download them again.'),
    rec: t('Con «ollama pull», una descarga de varios GB por modelo.', 'With “ollama pull”, several GB per model.'),
  },
  cacheTrabajo: {
    que: t('Archivos intermedios que un programa guarda para ir más rápido.', 'Intermediate files a program keeps to work faster.'),
    de: t('Los crea el programa que indica el nombre.', 'Created by the program in the name.'),
    si: t('La próxima vez tardará más mientras los rehace.', 'It will be slower next time while it rebuilds them.'),
    rec: t('Se rehacen al usar el programa, siempre que conserves los originales.', 'They are rebuilt when you use the program, as long as you keep the originals.'),
  },
  navegador: {
    que: t('Copias de páginas e imágenes que ya visitaste.', 'Copies of pages and images you already visited.'),
    de: t('Las crean tus navegadores.', 'Created by your browsers.'),
    si: t('Algunas webs cargarán más despacio la primera vez. Contraseñas, sesiones y marcadores no se tocan.', 'Some sites will load more slowly the first time. Passwords, sessions and bookmarks are not touched.'),
    rec: t('Se rehace al navegar.', 'It rebuilds as you browse.'),
  },
  restosSistema: {
    que: t('Restos del sistema que ya cumplieron su función.', 'System leftovers that have already served their purpose.'),
    de: t('Los creó el sistema operativo.', 'Created by the operating system.'),
    si: t('No podrás consultar esos datos antiguos ni volver a una versión anterior con ellos.', 'You will not be able to consult that old data or use it to roll back.'),
    rec: t('El sistema crea otros nuevos cuando los necesita; los antiguos no vuelven.', 'The system creates new ones when needed; the old ones do not come back.'),
  },
  instaladores: {
    que: t('Instaladores de programas que ya están instalados.', 'Installers for programs that are already installed.'),
    de: t('Los descargaste tú.', 'You downloaded them.'),
    si: t('Los programas instalados siguen funcionando.', 'The installed programs keep working.'),
    rec: t('Se descargan otra vez desde la web de cada programa.', 'Download them again from each program’s website.'),
  },
  juego: {
    que: t('Un juego instalado.', 'An installed game.'),
    de: t('Lo instaló la tienda de juegos.', 'Installed by the game store.'),
    si: t('No podrás jugar hasta reinstalarlo. Las partidas guardadas están en otra carpeta.', 'You cannot play it until you reinstall. Saved games live in another folder.'),
    rec: t('Desde la tienda, con una descarga completa.', 'From the store, with a full download.'),
  },
  personal: {
    que: t('Archivos tuyos.', 'Your own files.'), de: t('Los creaste o guardaste tú.', 'You created or saved them.'), si: PERSONAL_SI, rec: SIN_COPIA,
  },
  nube: {
    que: t('Archivos sincronizados con la nube.', 'Files synced with the cloud.'),
    de: t('Los gestiona el programa de sincronización.', 'Managed by the sync program.'),
    si: t('También pueden borrarse de la nube y de tus otros dispositivos.', 'They may also be deleted from the cloud and your other devices.'),
    rec: t('Desde la papelera del servicio, durante un plazo limitado.', 'From the service’s own trash, for a limited time.'),
  },
  instantaneas: {
    que: t('Fotos del estado del disco que permiten volver atrás.', 'Snapshots of the disk that let you go back in time.'),
    de: t('Las crea el sistema de copias.', 'Created by the backup system.'),
    si: t('Pierdes esos puntos de restauración.', 'You lose those restore points.'),
    rec: t('No se recuperan. Suelen caducar solas.', 'They cannot be recovered. They usually expire on their own.'),
  },
  aplicaciones: {
    que: t('Programas instalados y sus datos de trabajo.', 'Installed programs and their working data.'),
    de: t('Los instalaste tú o venían con el equipo.', 'You installed them, or they came with the computer.'),
    si: t('Los programas dejarían de funcionar. Desinstálalos desde el sistema si ya no los quieres.', 'The programs would stop working. Uninstall them from the system if you no longer want them.'),
    rec: NO_APLICA,
  },
  sistema: {
    que: t('Archivos que el sistema operativo necesita para arrancar y funcionar.', 'Files the operating system needs to start and run.'),
    de: t('Los gestiona el sistema operativo.', 'Managed by the operating system.'),
    si: t('El equipo podría no arrancar.', 'The computer might not start.'), rec: NO_APLICA,
  },
  privado: {
    que: t('Datos privados que otros programas necesitan intactos: sesiones, claves, correo o fotos catalogadas.', 'Private data other programs need intact: sessions, keys, mail or catalogued photos.'),
    de: t('Lo gestiona el programa que indica el nombre.', 'Managed by the program in the name.'),
    si: t('Perderías accesos o contenido que quizá no tengas en otro sitio.', 'You would lose access or content you may not have anywhere else.'), rec: NO_APLICA,
  },
} satisfies Record<string, Cuatro>
