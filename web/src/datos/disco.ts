/** El disco de ejemplo de la app: 40 capas y un millón exacto de archivos. */
export const MINERALES = {
  azurita: '#2F62B5', malaquita: '#1E8263', azufre: '#D9B81C', amatista: '#7A5AA6',
  cobre: '#B4693A', turquesa: '#2E9AA0', basalto: '#5A666B',
} as const
export type Mineral = keyof typeof MINERALES
export const FAMILIAS: Record<Mineral, string> = {
  azurita: 'Aplicaciones y juegos', malaquita: 'Desarrollo', azufre: 'Cachés y restos', amatista: 'Fotos, vídeo y audio',
  cobre: 'Descargas, copias y discos virtuales', turquesa: 'Documentos, correo y nube', basalto: 'Sistema y desconocido',
}
export type Veredicto = 'listo' | 'regenerable' | 'decide-tu' | 'en-uso' | 'protegido'
export const VEREDICTOS: Veredicto[] = ['listo', 'regenerable', 'decide-tu', 'en-uso', 'protegido']
export const NOMBRE_VEREDICTO: Record<Veredicto, string> = {
  listo: 'Listo para retirar', regenerable: 'Regenerable con coste', 'decide-tu': 'Decide tú', 'en-uso': 'En uso o con dependencias', protegido: 'Protegido',
}
export type Zona = 'desarrollo' | 'fotos-video' | 'aplicaciones' | 'juegos' | 'sistema' | 'descargas' | 'documentos'
export const ZONAS: { id: Zona; nombre: string }[] = [
  { id: 'desarrollo', nombre: 'Desarrollo' }, { id: 'fotos-video', nombre: 'Fotos y vídeo' }, { id: 'aplicaciones', nombre: 'Aplicaciones' },
  { id: 'juegos', nombre: 'Juegos' }, { id: 'sistema', nombre: 'Sistema' }, { id: 'descargas', nombre: 'Descargas' }, { id: 'documentos', nombre: 'Documentos' },
]
/** Lo que cuesta recuperar algo, de menos a más. Lo usa «reunir espacio». */
export type Coste = 0 | 1 | 2 | 3
export const NOMBRE_COSTE = ['Sin coste', 'Habrá que descargarlo', 'Habrá que generarlo', 'Cuesta bastante recuperarlo'] as const

export interface Capa { id: number; nombre: string; zona: Zona; mineral: Mineral; veredicto: Veredicto; gb: number; archivos: number; dias: number; ruta: string; coste: Coste; duda: boolean }

type Fila = [string, Mineral, Veredicto, number, number, number, string, Coste?, boolean?]
const FILAS: Record<Zona, Fila[]> = {
  desarrollo: [
    ['Código fuente y repositorios Git', 'turquesa', 'decide-tu', 8.7, 61240, 9, '~/proyectos'],
    ['Caché de npm y pnpm', 'azufre', 'listo', 3.1, 38410, 34, '~/.cache/pnpm', 1],
    ['Modelos de Ollama', 'malaquita', 'regenerable', 18.3, 42, 75, '~/.ollama/models', 3],
    ['Compilación de 9 proyectos Rust', 'malaquita', 'regenerable', 31.2, 96380, 130, '~/proyectos/*/target', 2],
    ['Dependencias de 14 proyectos de Node', 'malaquita', 'regenerable', 24.6, 512700, 240, '~/proyectos/*/node_modules', 1, true],
    ['Imágenes de Docker', 'malaquita', 'regenerable', 22.8, 48100, 310, '/var/lib/docker', 3],
    ['Volúmenes de Docker', 'malaquita', 'decide-tu', 9.4, 2310, 330, '/var/lib/docker/volumes'],
    ['Emuladores de Android', 'cobre', 'regenerable', 14.1, 1180, 560, '~/.android/avd', 3],
    ['Caché de Gradle', 'azufre', 'regenerable', 4.2, 21400, 600, '~/.gradle/caches', 0],
  ],
  'fotos-video': [
    ['Caché de DaVinci Resolve', 'azufre', 'regenerable', 12.1, 5230, 48, '~/Vídeos/CacheClip', 0],
    ['Grabaciones de pantalla', 'amatista', 'decide-tu', 9.6, 184, 160, '~/Vídeos/Grabaciones'],
    ['Biblioteca de fotos', 'amatista', 'protegido', 41.5, 32870, 290, '~/Imágenes/Biblioteca'],
    ['Proyectos de vídeo', 'amatista', 'decide-tu', 28.4, 1920, 480, '~/Vídeos/Proyectos'],
    ['Vídeos del móvil antiguo', 'amatista', 'decide-tu', 5.2, 612, 1380, '~/Vídeos/Móvil 2022'],
  ],
  aplicaciones: [
    ['Perfiles de navegador', 'azurita', 'protegido', 3.9, 8940, 2, '~/.config/navegadores'],
    ['Caché de navegadores', 'azufre', 'listo', 2.6, 27650, 6, '~/.cache/navegadores', 0],
    ['Datos de aplicaciones', 'azurita', 'en-uso', 11.2, 19300, 14, '~/.local/share'],
    ['Correo', 'turquesa', 'protegido', 3.4, 7720, 21, '~/.local/share/correo'],
    ['Aplicaciones instaladas', 'azurita', 'en-uso', 34.7, 52100, 95, '/opt'],
    ['Restos de aplicaciones desinstaladas', 'azurita', 'decide-tu', 2.1, 3310, 920, '~/.local/share/antiguas', undefined, true],
  ],
  juegos: [
    ['Sombreadores precompilados', 'azufre', 'listo', 0.6, 2140, 25, '~/.cache/shaders', 0],
    ['Valle Norte', 'azurita', 'regenerable', 14.6, 3460, 88, '~/Juegos/Valle Norte', 3],
    ['Órbita Cero', 'azurita', 'regenerable', 33.1, 5870, 400, '~/Juegos/Órbita Cero', 3],
    ['Partidas guardadas', 'turquesa', 'decide-tu', 0.3, 214, 410, '~/Juegos/Partidas'],
  ],
  sistema: [
    ['Memoria de hibernación e intercambio', 'basalto', 'en-uso', 6.4, 2, 1, '/swapfile'],
    ['Archivos temporales', 'azufre', 'listo', 0.9, 4120, 12, '/var/tmp', 0],
    ['Sistema operativo', 'basalto', 'protegido', 21.8, 0, 45, '/usr'],
    ['Registros y volcados de errores', 'azufre', 'listo', 1.3, 640, 140, '/var/log', 0],
    ['Actualizaciones ya instaladas', 'azufre', 'listo', 4.3, 1270, 210, '/var/cache/actualizaciones', 0],
    ['Instantáneas locales', 'cobre', 'decide-tu', 5.1, 6, 230, '/.instantaneas', undefined, true],
  ],
  descargas: [
    ['Documentos descargados', 'turquesa', 'decide-tu', 1.9, 830, 70, '~/Descargas'],
    ['Instaladores ya utilizados', 'cobre', 'listo', 1.4, 23, 320, '~/Descargas', 1],
    ['Archivos comprimidos', 'cobre', 'decide-tu', 5.1, 96, 450, '~/Descargas'],
    ['Vídeos descargados', 'amatista', 'decide-tu', 8.8, 41, 610, '~/Descargas'],
    ['Imágenes de disco', 'cobre', 'decide-tu', 6.2, 4, 830, '~/Descargas'],
  ],
  documentos: [
    ['Documentos de trabajo', 'turquesa', 'decide-tu', 7.3, 11240, 11, '~/Documentos/Trabajo'],
    ['Carpeta sincronizada', 'turquesa', 'decide-tu', 2.8, 4870, 55, '~/Nube'],
    ['Claves y certificados', 'turquesa', 'protegido', 0.0001, 14, 700, '~/.ssh'],
    ['Copia de seguridad del iPhone', 'cobre', 'decide-tu', 5.9, 9430, 1190, '~/Copias/iPhone'],
    ['Archivo antiguo', 'turquesa', 'decide-tu', 1.1, 2960, 2050, '~/Documentos/Archivo'],
  ],
}
export const CAPAS: Capa[] = ZONAS.flatMap(({ id: zona }) => FILAS[zona].map((f) => ({ zona, f }))).map(({ zona, f }, id) => ({
  id, zona, nombre: f[0], mineral: f[1], veredicto: f[2], gb: f[3], archivos: f[4], dias: f[5], ruta: f[6], coste: f[7] ?? 3, duda: f[8] ?? false,
}))
// Igual que en la app: el sistema operativo completa el millón.
CAPAS.find((c) => c.nombre === 'Sistema operativo')!.archivos = 1_000_000 - CAPAS.reduce((n, c) => n + c.archivos, 0)

export const suma = (v: Capa[]): number => v.reduce((n, c) => n + c.gb, 0)
export const TOTAL = suma(CAPAS)
export const POR_EDAD = [...CAPAS].sort((a, b) => a.dias - b.dias)
export const buscarCapa = (nombre: string): Capa => CAPAS.find((c) => c.nombre === nombre)!

const coma = (n: number, d: number) => n.toFixed(d).replace('.', ',')
export function tamano(gb: number): string {
  if (gb >= 100) return `${Math.round(gb)} GB`
  if (gb >= 1) return `${coma(gb, 1).replace(',0', '')} GB`
  if (gb >= 0.001) return `${Math.round(gb * 1000)} MB`
  return `${Math.round(gb * 1e6)} KB`
}
export const miles = (n: number): string => String(Math.round(n)).replace(/\B(?=(\d{3})+$)/g, '.')
export function edad(dias: number): string {
  if (dias <= 1) return 'hoy'
  if (dias < 30) return `hace ${dias} días`
  if (dias < 345) { const m = Math.max(1, Math.round(dias / 30.44)); return `hace ${m} ${m === 1 ? 'mes' : 'meses'}` }
  const a = Math.max(1, Math.round(dias / 365.25)); return `hace ${a} ${a === 1 ? 'año' : 'años'}`
}

/**
 * El algoritmo de «reunir espacio», traducido de `diskspace-classify`.
 * Toma grados enteros (riesgo y coste) hasta el que cubre lo que falta; de ese,
 * la pieza más pequeña que baste. Al final quita lo que sobre, por lo más caro.
 */
export function reunir(objetivo: number, capas: Capa[] = CAPAS): Capa[] {
  const grado = (c: Capa) => VEREDICTOS.indexOf(c.veredicto) * 10 + c.coste
  const piezas = capas.filter((c) => c.gb > 0 && (c.veredicto === 'listo' || c.veredicto === 'regenerable')).sort((a, b) => grado(a) - grado(b) || a.gb - b.gb || a.id - b.id)
  const grados = new Map<number, Capa[]>()
  for (const p of piezas) grados.set(grado(p), [...(grados.get(grado(p)) ?? []), p])
  const v: Capa[] = []
  let falta = objetivo
  for (const g of grados.values()) {
    while (falta > 1e-9 && g.length) {
      const s = suma(g)
      if (s <= falta) { falta -= s; v.push(...g.splice(0)); break }
      const i = g.findIndex((p) => p.gb >= falta)
      const [p] = g.splice(i < 0 ? g.length - 1 : i, 1)
      falta = Math.max(0, falta - p!.gb)
      v.push(p!)
    }
  }
  let total = suma(v)
  return v.sort((a, b) => grado(b) - grado(a) || a.gb - b.gb || a.id - b.id)
    .filter((p) => { const sobra = total - p.gb >= objetivo - 1e-9; if (sobra) total -= p.gb; return !sobra })
    .sort((a, b) => grado(a) - grado(b) || b.gb - a.gb || a.id - b.id)
}
