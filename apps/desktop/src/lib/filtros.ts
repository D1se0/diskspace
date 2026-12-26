/** El lenguaje de búsqueda visto desde los controles: leer y escribir filtros `clave:valor`. */
export interface Trozo { texto: string; literal: boolean; desde: number; hasta: number }

/** Separa por espacios, salvo entre comillas, igual que el núcleo. */
export function trozos(s: string): Trozo[] {
  const v: Trozo[] = []
  let t: Trozo | null = null
  let dentro = false
  let i = 0
  for (const c of s) {
    const comilla = '"«»“”'.includes(c)
    if (!dentro && !comilla && /\s/.test(c)) {
      if (t) v.push(t)
      t = null
    } else {
      t ??= { texto: '', literal: comilla, desde: i, hasta: i }
      if (comilla) dentro = !dentro
      else t.texto += c
      t.hasta = i + c.length
    }
    i += c.length
  }
  if (t) v.push(t)
  return v.filter((x) => x.texto.trim())
}

/** Minúsculas y sin tildes. */
export const plegar = (s: string): string => s.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase()

/** Nombres de cada filtro. El primero es el español y el segundo el inglés. */
export const CLAVES = {
  tipo: ['tipo', 'type', 'kind'],
  tamano: ['tamaño', 'size'],
  edad: ['edad', 'age'],
  veredicto: ['veredicto', 'verdict'],
  ruta: ['en', 'in', 'ruta', 'path'],
} as const
export type Clave = keyof typeof CLAVES

const esDe = (t: Trozo, clave: Clave): boolean => !t.literal && t.texto.includes(':') && (CLAVES[clave] as readonly string[]).some((k) => plegar(k) === plegar(t.texto.slice(0, t.texto.indexOf(':'))))

/** Valor del filtro en el texto, o vacío si no está. */
export function valorDe(texto: string, clave: Clave): string {
  const t = trozos(texto).find((x) => esDe(x, clave))
  return t ? t.texto.slice(t.texto.indexOf(':') + 1) : ''
}

/** Escribe, cambia o quita un filtro sin tocar el resto del texto. */
export function poner(texto: string, clave: Clave, valor: string, ingles: boolean): string {
  const limpio = valor.replace(/["«»“”]/g, '').trim()
  const nuevo = limpio ? `${CLAVES[clave][ingles ? 1 : 0]}:${/\s/.test(limpio) ? `"${limpio}"` : limpio}` : ''
  const suyos = trozos(texto).filter((x) => esDe(x, clave))
  let s = texto
  for (const [i, t] of [...suyos.entries()].reverse()) s = s.slice(0, t.desde) + (i ? '' : nuevo) + s.slice(t.hasta)
  if (!suyos.length) s = `${s} ${nuevo}`
  return s.replace(/ {2,}/g, ' ').trim()
}

interface Opcion { es: string; en: string }
const o = (es: string, en = es): Opcion => ({ es, en })
/** Lo que ofrecen los desplegables, tal como se escribe. */
export const OPCIONES = {
  tipo: [o('video'), o('foto', 'photo'), o('audio'), o('documento', 'document'), o('comprimido', 'archive'), o('instalador', 'installer'), o('copia', 'backup'), o('maquina', 'vm'), o('modelo', 'model'), o('cache'), o('carpeta', 'folder')],
  tamano: [o('>10MB'), o('>100MB'), o('>1GB'), o('>10GB')],
  edad: [o('<1m'), o('>6m'), o('>1a', '>1y'), o('>3a', '>3y')],
  veredicto: [o('listo', 'ready'), o('regenerable'), o('decide', 'you-decide'), o('uso', 'in-use'), o('protegido', 'protected')],
} as const
export type ClaveOpcion = keyof typeof OPCIONES

/** Posición de la opción que coincide con el texto; -1 si hay un valor propio. */
export const elegida = (clave: ClaveOpcion, valor: string): number => OPCIONES[clave].findIndex((x) => plegar(x.es) === plegar(valor) || plegar(x.en) === plegar(valor))
