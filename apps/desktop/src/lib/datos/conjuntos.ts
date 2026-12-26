import type { Categoria } from '../contrato/Categoria'
import type { Textos } from '../contrato/Textos'
import type { Veredicto } from '../contrato/Veredicto'
import type { Zona } from '../contrato/Zona'
import type { Clase } from './textos-ficha'

/** Descripción de una capa simulada. Tamaños en bytes, edad en días. */
export interface Semilla {
  nombre: Textos
  categoria: Categoria
  veredicto: Veredicto
  bytes: number
  archivos: number
  dias: number
  clase: Clase
  ruta: string
  patron: string
  hijos?: string[]
  dudosa?: boolean
  maximo?: boolean
}

export interface Conjunto {
  total: number
  noAccesible: number
  zonas: { zona: Zona; capas: Semilla[] }[]
}

export const NOMBRES_CONJUNTO = ['normal', 'vacio', 'un-archivo', 'gigante', 'nombres', 'extremo'] as const
export type NombreConjunto = (typeof NOMBRES_CONJUNTO)[number]

const GB = 1e9
type Extra = Pick<Semilla, 'hijos' | 'dudosa' | 'maximo'>
const s = (
  es: string, en: string, categoria: Categoria, veredicto: Veredicto, gb: number, archivos: number,
  dias: number, clase: Clase, ruta: string, patron: string, extra: Extra = {},
): Semilla => ({ nombre: { es, en }, categoria, veredicto, bytes: Math.round(gb * GB), archivos, dias, clase, ruta, patron, ...extra })

const normal: Conjunto = {
  total: 512 * GB,
  noAccesible: 6.3 * GB,
  zonas: [
    { zona: 'desarrollo', capas: [
      s('Código fuente y repositorios Git', 'Source code and Git repositories', 'documentos', 'decide-tu', 8.7, 61_240, 9, 'personal', '~/proyectos', 'modulo-#.ts'),
      s('Caché de npm y pnpm', 'npm and pnpm cache', 'caches', 'listo', 3.1, 38_410, 34, 'cachePaquetes', '~/.cache/pnpm', '#.tgz'),
      s('Modelos de Ollama', 'Ollama models', 'modelos-ia', 'regenerable', 18.3, 42, 75, 'modelos', '~/.ollama/models', 'sha256-#', { hijos: ['general-8b', 'codigo-7b', 'vision-11b', 'embeddings'] }),
      s('Compilación de 9 proyectos Rust', 'Build output of 9 Rust projects', 'artefactos-compilacion', 'regenerable', 31.2, 96_380, 130, 'compilacion', '~/proyectos/*/target', 'lib#.rlib', { hijos: ['cartografo', 'servidor-mareas', 'motor-fisico', 'visor-lidar', 'cli-notas', 'proxy-local', 'juego-tetris', 'curso-rust', 'prueba-wasm'] }),
      s('Dependencias de 14 proyectos de Node', 'Dependencies of 14 Node projects', 'dependencias-desarrollo', 'regenerable', 24.6, 512_700, 240, 'dependencias', '~/proyectos/*/node_modules', 'index-#.js', { dudosa: true, hijos: ['tienda-2024', 'panel-clientes', 'web-estudio', 'blog-viejo', 'api-reservas', 'curso-react', 'landing-otoño', 'extension-navegador', 'mapa-rutas', 'generador-pdf', 'bot-avisos', 'plantilla-correo', 'demo-canvas', 'prueba-svelte'] }),
      s('Imágenes de Docker', 'Docker images', 'contenedores', 'regenerable', 22.8, 48_100, 310, 'contenedores', '/var/lib/docker', 'layer-#.tar', { maximo: true, hijos: ['postgres:16', 'node:22', 'tensorflow', 'servidor-mareas:dev', 'redis:7', 'nginx'] }),
      s('Volúmenes de Docker', 'Docker volumes', 'bases-datos', 'decide-tu', 9.4, 2_310, 330, 'volumenes', '/var/lib/docker/volumes', 'base-#'),
      s('Emuladores de Android', 'Android emulators', 'maquinas-virtuales', 'regenerable', 14.1, 1_180, 560, 'emuladores', '~/.android/avd', 'imagen-#.img', { hijos: ['Pixel 8 API 35', 'Pixel 6 API 33', 'Tablet API 34'] }),
      s('Caché de Gradle', 'Gradle cache', 'caches', 'regenerable', 4.2, 21_400, 600, 'cacheTrabajo', '~/.gradle/caches', 'modulo-#.jar'),
    ] },
    { zona: 'fotos-video', capas: [
      s('Caché de DaVinci Resolve', 'DaVinci Resolve cache', 'caches', 'regenerable', 12.1, 5_230, 48, 'cacheTrabajo', '~/Vídeos/CacheClip', 'cache-#.dvcc'),
      s('Grabaciones de pantalla', 'Screen recordings', 'video', 'decide-tu', 9.6, 184, 160, 'personal', '~/Vídeos/Grabaciones', 'grabacion-#.mp4'),
      s('Biblioteca de fotos', 'Photo library', 'fotos', 'protegido', 41.5, 32_870, 290, 'privado', '~/Imágenes/Biblioteca', 'IMG_#.heic'),
      s('Proyectos de vídeo', 'Video projects', 'video', 'decide-tu', 28.4, 1_920, 480, 'personal', '~/Vídeos/Proyectos', 'toma-#.mov', { hijos: ['Boda Lucía y Marc', 'Documental río Segre', 'Promo estudio', 'Viaje Islandia'] }),
      s('Vídeos del móvil antiguo', 'Videos from your old phone', 'video', 'decide-tu', 5.2, 612, 1380, 'personal', '~/Vídeos/Móvil 2022', 'VID_#.mp4'),
    ] },
    { zona: 'aplicaciones', capas: [
      s('Perfiles de navegador', 'Browser profiles', 'datos-apps', 'protegido', 3.9, 8_940, 2, 'privado', '~/.config/navegadores', 'perfil-#.db'),
      s('Caché de navegadores', 'Browser cache', 'caches', 'listo', 2.6, 27_650, 6, 'navegador', '~/.cache/navegadores', 'f_#'),
      s('Datos de aplicaciones', 'Application data', 'datos-apps', 'en-uso', 11.2, 19_300, 14, 'aplicaciones', '~/.local/share', 'datos-#.db'),
      s('Correo', 'Mail', 'correo', 'protegido', 3.4, 7_720, 21, 'privado', '~/.local/share/correo', 'mensaje-#.eml'),
      s('Aplicaciones instaladas', 'Installed applications', 'aplicaciones', 'en-uso', 34.7, 52_100, 95, 'aplicaciones', '/opt', 'lib#.so', { hijos: ['DaVinci Resolve', 'Android Studio', 'Blender', 'LibreOffice', 'Navegadores', 'Visual Studio Code', 'Inkscape'] }),
      s('Restos de aplicaciones desinstaladas', 'Leftovers from removed applications', 'datos-apps', 'decide-tu', 2.1, 3_310, 920, 'personal', '~/.local/share/antiguas', 'resto-#', { dudosa: true }),
    ] },
    { zona: 'juegos', capas: [
      s('Sombreadores precompilados', 'Precompiled shaders', 'caches', 'listo', 0.6, 2_140, 25, 'cacheTrabajo', '~/.cache/shaders', 'shader-#.bin'),
      s('Valle Norte', 'Valle Norte', 'juegos', 'regenerable', 14.6, 3_460, 88, 'juego', '~/Juegos/Valle Norte', 'datos-#.pak'),
      s('Órbita Cero', 'Órbita Cero', 'juegos', 'regenerable', 33.1, 5_870, 400, 'juego', '~/Juegos/Órbita Cero', 'nivel-#.pak'),
      s('Partidas guardadas', 'Saved games', 'documentos', 'decide-tu', 0.3, 214, 410, 'personal', '~/Juegos/Partidas', 'partida-#.sav'),
    ] },
    { zona: 'sistema', capas: [
      s('Memoria de hibernación e intercambio', 'Hibernation and swap', 'sistema', 'en-uso', 6.4, 2, 1, 'aplicaciones', '/swapfile', 'intercambio-#'),
      s('Archivos temporales', 'Temporary files', 'temporales', 'listo', 0.9, 4_120, 12, 'restosSistema', '/var/tmp', 'tmp-#'),
      s('Sistema operativo', 'Operating system', 'sistema', 'protegido', 21.8, 0, 45, 'sistema', '/usr', 'lib#.so'),
      s('Registros y volcados de errores', 'Logs and crash dumps', 'registros', 'listo', 1.3, 640, 140, 'restosSistema', '/var/log', 'registro-#.log'),
      s('Actualizaciones ya instaladas', 'Updates already installed', 'actualizaciones-antiguas', 'listo', 4.3, 1_270, 210, 'restosSistema', '/var/cache/actualizaciones', 'paquete-#'),
      s('Instantáneas locales', 'Local snapshots', 'copias-seguridad', 'decide-tu', 5.1, 6, 230, 'instantaneas', '/.instantaneas', 'instantanea-#', { maximo: true, dudosa: true }),
    ] },
    { zona: 'descargas', capas: [
      s('Documentos descargados', 'Downloaded documents', 'documentos', 'decide-tu', 1.9, 830, 70, 'personal', '~/Descargas', 'documento-#.pdf'),
      s('Instaladores ya utilizados', 'Installers already used', 'descargas', 'listo', 1.4, 23, 320, 'instaladores', '~/Descargas', 'instalador-#.exe'),
      s('Archivos comprimidos', 'Compressed archives', 'comprimidos', 'decide-tu', 5.1, 96, 450, 'personal', '~/Descargas', 'entrega-#.zip'),
      s('Vídeos descargados', 'Downloaded videos', 'video', 'decide-tu', 8.8, 41, 610, 'personal', '~/Descargas', 'video-#.mkv'),
      s('Imágenes de disco', 'Disk images', 'descargas', 'decide-tu', 6.2, 4, 830, 'personal', '~/Descargas', 'imagen-#.iso'),
    ] },
    { zona: 'documentos', capas: [
      s('Documentos de trabajo', 'Work documents', 'documentos', 'decide-tu', 7.3, 11_240, 11, 'personal', '~/Documentos/Trabajo', 'informe-#.odt'),
      s('Carpeta sincronizada', 'Synced folder', 'nube', 'decide-tu', 2.8, 4_870, 55, 'nube', '~/Nube', 'compartido-#.docx'),
      s('Claves y certificados', 'Keys and certificates', 'documentos', 'protegido', 0.0001, 14, 700, 'privado', '~/.ssh', 'clave-#'),
      s('Copia de seguridad del iPhone', 'iPhone backup', 'copias-seguridad', 'decide-tu', 5.9, 9_430, 1190, 'personal', '~/Copias/iPhone', '#.mddata'),
      s('Archivo antiguo', 'Old archive', 'documentos', 'decide-tu', 1.1, 2_960, 2050, 'personal', '~/Documentos/Archivo', 'escaneo-#.pdf'),
    ] },
  ],
}
// El sistema operativo completa el millón exacto de archivos.
const so = normal.zonas[4]!.capas[2]!
so.archivos = 1_000_000 - normal.zonas.flatMap((z) => z.capas).reduce((n, c) => n + c.archivos, 0)

const LARGO = 'informe_final_definitivo_revisado_'.repeat(8).slice(0, 251) + '.pdf'

export function conjunto(nombre: NombreConjunto): Conjunto {
  switch (nombre) {
    case 'normal':
      return normal
    case 'vacio':
      return { total: 512 * GB, noAccesible: 0, zonas: [] }
    case 'un-archivo':
      return { total: 512 * GB, noAccesible: 0, zonas: [{ zona: 'documentos', capas: [
        s('nota.txt', 'nota.txt', 'documentos', 'decide-tu', 0.000004, 1, 3, 'personal', '~/Documentos/nota.txt', 'nota.txt')] }] }
    case 'gigante':
      return { total: 512 * GB, noAccesible: 0, zonas: normal.zonas.map((z, i) => ({ zona: z.zona, capas:
        i === 1 ? [s('Disco virtual de Windows', 'Windows virtual disk', 'maquinas-virtuales', 'decide-tu', 460, 1, 220, 'personal', '~/VM/windows.vmdk', 'windows.vmdk')]
          : z.capas.map((c) => ({ ...c, bytes: Math.round(c.bytes * 0.055) })) })) }
    case 'nombres':
      return { total: 256 * GB, noAccesible: 0, zonas: [
        { zona: 'documentos', capas: [
          s(LARGO, LARGO, 'documentos', 'decide-tu', 40, 1, 20, 'personal', `~/${LARGO}`, LARGO),
          s('التقرير السنوي النهائي للمشروع', 'التقرير السنوي النهائي للمشروع', 'documentos', 'decide-tu', 30, 12, 200, 'personal', '~/التقرير', 'تقرير-#.pdf'),
          s('2024年度の写真と動画のバックアップ', '2024年度の写真と動画のバックアップ', 'copias-seguridad', 'decide-tu', 25, 300, 500, 'personal', '~/写真', '写真-#.jpg')] },
        { zona: 'descargas', capas: [
          s('🎉 fiesta 👩‍👩‍👧 2023 🏔️', '🎉 fiesta 👩‍👩‍👧 2023 🏔️', 'fotos', 'decide-tu', 35, 420, 300, 'personal', '~/🎉', '🎉-#.jpg'),
          s('factura\u202Efdp.exe', 'factura\u202Efdp.exe', 'descargas', 'decide-tu', 12, 1, 40, 'personal', '~/factura\u202Efdp.exe', 'factura.exe'),
          s('línea uno\nlínea dos\u0007', 'línea uno\nlínea dos\u0007', 'desconocido', 'decide-tu', 9, 1, 900, 'personal', '~/raro', 'raro', { dudosa: true })] }] }
    case 'extremo':
      return { total: 20_000 * GB, noAccesible: 0, zonas: [
        { zona: 'fotos-video', capas: [
          s('Archivo de rodajes', 'Footage archive', 'video', 'decide-tu', 18_400, 90_000, 700, 'personal', '/mnt/rodajes', 'toma-#.mxf'),
          s('Caché de vídeo', 'Video cache', 'caches', 'listo', 900, 12_000, 20, 'cacheTrabajo', '/mnt/cache', 'cache-#')] },
        { zona: 'documentos', capas: [s('Marcadores vacíos', 'Empty placeholders', 'documentos', 'decide-tu', 0, 3, 5, 'personal', '~/vacios', 'vacio-#')] }] }
  }
}
