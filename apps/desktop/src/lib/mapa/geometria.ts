import type { Capa } from '../contrato/Capa'

export const DIA = 86_400_000
/** Horizontes de la regla de profundidad, en días. */
export const HORIZONTES = [0, 30, 182, 365, 1095] as const
export type Horizonte = (typeof HORIZONTES)[number]

/** Hijos de una capa ya consultados: los mayores y el total. */
export interface Contenido {
  bytes: number
  elementos: number
  /** Cuántos hijos hay en total, visibles o no. */
  hijos: number
  mayores: Capa[]
}

export interface Tramo {
  capa: Capa | null
  /** Posición en `mayores` desde la que empieza el sedimento fino. */
  desde: number
  bytes: number
  elementos: number
  inicio: number
  largo: number
}

/** Grosor mínimo con el que una capa se dibuja por separado. */
export const MINIMO = 7

/**
 * Reparte una longitud entre las capas, en proporción a su tamaño.
 * Lo que no llega al mínimo se reúne en un tramo final de sedimento fino:
 * nada desaparece sin decirlo.
 */
export function repartir(c: Contenido, longitud: number): Tramo[] {
  if (c.elementos <= 0) return []
  const escala = c.bytes > 0 ? longitud / c.bytes : 0
  let n = 0
  while (n < c.mayores.length && c.mayores[n]!.enDisco * escala >= MINIMO) n++
  // Un único resto se muestra con su nombre, no como sedimento.
  if (c.hijos - n === 1 && c.mayores[n]) n++
  const visibles = c.mayores.slice(0, n)
  const tramos: Tramo[] = visibles
    .toSorted((a, b) => b.fecha - a.fecha || a.id - b.id)
    .map((capa) => ({ capa, desde: 0, bytes: capa.enDisco, elementos: capa.elementos, inicio: 0, largo: Math.max(MINIMO, capa.enDisco * escala) }))
  if (c.hijos > n) {
    const bytes = Math.max(0, c.bytes - visibles.reduce((t, v) => t + v.enDisco, 0))
    const elementos = c.elementos - visibles.reduce((t, v) => t + v.elementos, 0)
    tramos.push({ capa: null, desde: n, bytes, elementos, inicio: 0, largo: Math.max(MINIMO, bytes * escala) })
  }
  // Los mínimos pueden sumar unos píxeles de más: se descuentan de los tramos grandes.
  const exceso = tramos.reduce((t, x) => t + x.largo, 0) - Math.max(longitud, MINIMO)
  if (exceso > 0) {
    const margen = tramos.reduce((t, x) => t + (x.largo - MINIMO), 0)
    if (margen > exceso) for (const x of tramos) x.largo -= ((x.largo - MINIMO) / margen) * exceso
  }
  let y = 0
  for (const x of tramos) {
    x.inicio = y
    y += x.largo
  }
  return tramos
}

/** Distancia desde el inicio a la que se alcanza cada antigüedad. */
export function horizontes(tramos: Tramo[], ahora: number): number[] {
  const datados = tramos.filter((t) => t.capa)
  const fin = datados.length ? datados.at(-1)!.inicio + datados.at(-1)!.largo : 0
  return HORIZONTES.map((dias) => (dias === 0 ? 0 : (datados.find((t) => ahora - t.capa!.fecha >= dias * DIA)?.inicio ?? fin)))
}

export interface Rect { x: number; y: number; w: number; h: number }

export interface Pieza extends Rect {
  clave: string
  tramo: Tramo
  /** Capa que contiene el tramo. */
  padre: number
  eje: 'v' | 'h'
  /** -1 en el testigo; si no, número de fila. */
  fila: number
  abierta: boolean
  /** Último tramo del testigo o de la fila. */
  fin: boolean
  origen: Rect | null
}

export interface Testigo { zona: Capa; x: number; w: number; paso: number; techo: number; base: number; horizontes: number[] }
export interface Fila extends Rect { horizontes: number[]; padre: Rect | null; eje: 'v' | 'h' }
export interface Escena { piezas: Pieza[]; testigos: Testigo[]; filas: Fila[]; base: number }

export interface Medidas {
  ancho: number
  alto: number
  /** Hueco reservado al titular: ningún testigo entra en él. */
  titular: { x: number; alto: number }
}

export const REGLA = 74
export const PIE = 66
const TECHO = 26

export function columnas(ancho: number, n: number): { x: number; paso: number; w: number }[] {
  const paso = Math.min(n < 5 ? 280 : 400, (ancho - REGLA - 12) / Math.max(1, n))
  const w = Math.max(34, Math.min(100, paso * (paso < 135 ? 0.35 : 0.4)))
  return Array.from({ length: n }, (_, i) => ({ x: REGLA + i * paso, paso, w }))
}

export const claveDe = (t: Tramo, padre: number) => (t.capa ? `c${t.capa.id}` : `s${padre}-${t.desde}`)

export function escenaSuperficie(zonas: { zona: Capa; contenido: Contenido }[], m: Medidas, ahora: number, escalaFija?: number, piso = 0): Escena & { escala: number } {
  const orden = zonas
  const cols = columnas(m.ancho, orden.length)
  const base = m.alto - PIE
  const util = Math.max(60, base - TECHO)
  let escala = escalaFija ?? Infinity
  if (escalaFija === undefined)
    // `piso` evita que el primer testigo llene la pantalla cuando aún se está leyendo.
    orden.forEach((z, i) => {
      const c = cols[i]!
      const tapado = c.x + c.w > m.titular.x - 12
      const libre = tapado ? Math.max(60, util - m.titular.alto) : util
      if (z.contenido.bytes > 0) escala = Math.min(escala, libre / Math.max(piso, z.contenido.bytes))
    })
  if (!Number.isFinite(escala)) escala = 0
  const piezas: Pieza[] = []
  const testigos = orden.map((z, i): Testigo => {
    const c = cols[i]!
    const tramos = repartir(z.contenido, z.contenido.bytes * escala)
    const alto = tramos.reduce((t, x) => t + x.largo, 0)
    for (const [k, t] of tramos.entries())
      piezas.push({ clave: claveDe(t, z.zona.id), tramo: t, padre: z.zona.id, eje: 'v', fila: -1, abierta: false, fin: k === tramos.length - 1, origen: null, x: c.x, y: base - alto + t.inicio, w: c.w, h: t.largo })
    return { zona: z.zona, x: c.x, w: c.w, paso: c.paso, techo: base - alto, base, horizontes: horizontes(tramos, ahora).map((h) => base - alto + h) }
  })
  return { piezas, testigos, filas: [], base, escala }
}

const anchoAbierto = (ancho: number) => Math.max(34, Math.min(90, ancho * 0.05))
/** Margen izquierdo común del título y de las filas al abrir una capa. */
export const inicioFilas = (ancho: number) => REGLA + anchoAbierto(ancho) + 56

export interface Paso { id: number; desde: number }

/** El testigo elegido queda a la izquierda y cada nivel se tiende en horizontal. */
export function escenaAbierta(
  zona: { zona: Capa; contenido: Contenido }, camino: Paso[], contenidos: Contenido[], m: Medidas, ahora: number,
): Escena {
  const base = m.alto - PIE
  const w = anchoAbierto(m.ancho)
  const altoTestigo = Math.max(80, base - TECHO)
  const tramos = repartir(zona.contenido, altoTestigo)
  const clavePaso = (p: Paso) => (p.desde ? `s${p.id}-${p.desde}` : `c${p.id}`)
  const piezas: Pieza[] = tramos.map((t, k) => ({
    fin: k === tramos.length - 1, clave: claveDe(t, zona.zona.id), tramo: t, padre: zona.zona.id, eje: 'v', fila: -1, abierta: claveDe(t, zona.zona.id) === clavePaso(camino[0]!),
    origen: null, x: REGLA, y: TECHO + t.inicio, w, h: t.largo }))
  const testigos: Testigo[] = [{ zona: zona.zona, x: REGLA, w, paso: w + 60, techo: TECHO, base: TECHO + tramos.reduce((t, x) => t + x.largo, 0), horizontes: horizontes(tramos, ahora).map((h) => TECHO + h) }]
  const x = inicioFilas(m.ancho)
  const ancho = m.ancho - x - 24
  const n = contenidos.length
  const hueco = 34
  const etiquetas = 92
  const cinta = 30
  const arriba = m.titular.alto + 12
  const altoActiva = Math.max(64, Math.min(Math.max(330, m.alto * 0.42), base - arriba - etiquetas - Math.min(n - 1, 2) * (cinta + hueco)))
  const filas: Fila[] = []
  let y = arriba
  let previa: Rect | null = piezas.find((p) => p.abierta) ?? null
  let eje: 'v' | 'h' = 'v'
  // Solo caben tres niveles a la vez; los anteriores siguen en la ruta escrita.
  const primera = Math.max(0, n - 3)
  contenidos.forEach((c, i) => {
    if (i < primera) return
    const activa = i === n - 1
    const h = activa ? altoActiva : cinta
    const ts = repartir(c, ancho)
    const siguiente = camino[i + 1]
    const fila: Pieza[] = ts.map((t, k) => ({
      fin: k === ts.length - 1,
      clave: claveDe(t, camino[i]!.id), tramo: t, padre: camino[i]!.id, eje: 'h', fila: i,
      abierta: !!siguiente && claveDe(t, camino[i]!.id) === clavePaso(siguiente),
      origen: previa, x: x + t.inicio, y, w: t.largo, h }))
    piezas.push(...fila)
    filas.push({ x, y, w: ancho, h, padre: previa, eje, horizontes: horizontes(ts, ahora).map((d) => x + d) })
    previa = fila.find((p) => p.abierta) ?? null
    eje = 'h'
    y += h + hueco
  })
  return { piezas, testigos, filas, base }
}
