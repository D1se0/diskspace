import { CAPAS, POR_EDAD, TOTAL, VEREDICTOS, ZONAS, suma, tamano, type Capa, type Veredicto } from '../datos/disco'
import type { Cuadro, Linea, Meta, Pose, Rotulo } from './testigo'

const FUERA: Meta = { cx: 0, y: 0, w: 0, h: 0, a: 0 }
const vacio = (): Meta[] => CAPAS.map(() => ({ ...FUERA }))

/** Reparte una altura entre capas según su tamaño, sin que ninguna desaparezca. */
export function repartir(capas: Capa[], alto: number, minimo: number): number[] {
  const t = suma(capas) || 1
  const chicas = capas.map((c) => (c.gb / t) * alto < minimo)
  const fijo = chicas.filter(Boolean).length * minimo
  const resto = capas.reduce((n, c, i) => n + (chicas[i] ? 0 : c.gb), 0) || 1
  return capas.map((c, i) => (chicas[i] ? minimo : (c.gb / resto) * Math.max(0, alto - fijo)))
}
function apilar(p: Meta[], capas: Capa[], cx: number, y: number, w: number, alto: number, o: { minimo?: number; hueco?: number; mas?: (c: Capa) => Partial<Meta> } = {}): number {
  const h = repartir(capas, alto, o.minimo ?? 2)
  capas.forEach((c, i) => {
    p[c.id] = { cx, y, w, h: h[i]!, ...o.mas?.(c) }
    y += h[i]! + (o.hueco ?? 0)
  })
  return y
}
export const deVeredicto = (v: Veredicto): Capa[] => POR_EDAD.filter((c) => c.veredicto === v)
const deZona = (z: string): Capa[] => POR_EDAD.filter((c) => c.zona === z)

/** Portada: el testigo es la «i» de Diskspace. Su punto es lo primero que se puede retirar. */
export const superficie: Pose = ({ r, p, H, t }) => {
  const piezas = vacio()
  const punto = CAPAS.find((c) => c.nombre === 'Caché de navegadores')!
  const w = r.w * (1 + p * 0.5)
  const alto = r.w * 0.74
  const salto = Math.abs(Math.sin(t * 1.7)) * r.w * 0.1
  piezas[punto.id] = { cx: r.x + r.w / 2, y: r.y - salto - p * H * 0.1, w, h: alto * 0.72 }
  apilar(piezas, POR_EDAD.filter((c) => c !== punto), r.x + r.w / 2, r.y + alto + r.w * 0.34, w, H * 1.5, { minimo: 7 })
  return { piezas }
}

/** Todo el disco en una sola columna, por antigüedad. */
export const columna: Pose = ({ r, p, W }) => {
  const piezas = vacio()
  const estrecho = W < 900
  const w = Math.min(r.w * (estrecho ? 0.34 : 0.44), 250)
  const cx = r.x + r.w * (estrecho ? 0.24 : 0.36)
  const hueco = p * 5
  const alto = r.h * 0.94 - hueco * CAPAS.length
  apilar(piezas, POR_EDAD, cx, r.y + r.h * 0.03, w, alto, { minimo: 2.5, hueco })
  const grandes = [...POR_EDAD].sort((a, b) => b.gb - a.gb).slice(0, estrecho ? 6 : 9)
  return { piezas, rotulos: grandes.map((c) => ({ pieza: c.id, texto: estrecho && c.nombre.length > 24 ? `${c.nombre.slice(0, 22)}…` : c.nombre, sub: tamano(c.gb) })) }
}

/** Las mismas capas, reordenadas por lo que se puede hacer con ellas. */
export const veredictos: Pose<{ elegido: Veredicto }> = ({ r, W, q }) => {
  const piezas = vacio()
  const rotulos: Rotulo[] = []
  const estrecho = W < 900
  const w = Math.min(r.w * 0.4, 230)
  const hueco = estrecho ? 20 : 40
  const util = r.h * 0.95 - hueco * 4
  let y = r.y + r.h * 0.03
  for (const v of VEREDICTOS) {
    const capas = deVeredicto(v)
    const alto = Math.max(16, (suma(capas) / TOTAL) * util * 0.94)
    const mio = v === q.elegido
    apilar(piezas, capas, r.x + r.w * (estrecho ? 0.3 : 0.4) + (mio ? (estrecho ? 14 : 38) : 0), y, w * (mio ? 1.12 : 1), alto, { minimo: 1.6, mas: () => ({ tenue: mio ? 0 : 0.55 }) })
    if (mio) rotulos.push({ pieza: capas[Math.floor(capas.length / 2)]!.id, texto: tamano(suma(capas)), sub: `${capas.length} capas`, fuerte: true })
    y += alto + hueco
  }
  return { piezas, rotulos }
}

export type Lectura = 'profundidad' | 'grosor' | 'textura' | 'color' | 'grieta'
const FECHAS = [{ d: 30, t: '1 mes' }, { d: 182, t: '6 meses' }, { d: 365, t: '1 año' }, { d: 1095, t: '3 años' }]

/** El mapa de la app: siete zonas sobre una base común. */
export const mapa: Pose<{ lectura: Lectura; pulso: number }> = ({ r, W, q }) => {
  const piezas = vacio()
  const rotulos: Rotulo[] = []
  const estrecho = W < 900
  const zonas = ZONAS.map((z) => ({ ...z, capas: deZona(z.id) }))
  const margen = estrecho ? 58 : 62
  const paso = (r.w - margen) / 7
  const w = Math.min(paso * 0.72, 118)
  const mayor = suma(zonas[0]!.capas)
  const base = r.y + r.h - (paso < 100 && !estrecho ? 78 : 46)
  const alto = r.h - (paso < 100 && !estrecho ? 116 : 84)
  const filtro = (c: Capa): Partial<Meta> => {
    if (q.lectura === 'textura') return { tenue: c.veredicto === VEREDICTOS[q.pulso % 5] ? 0 : 0.8 }
    if (q.lectura === 'color') return { tenue: c.mineral === (['malaquita', 'azufre', 'amatista', 'azurita', 'cobre', 'turquesa', 'basalto'] as const)[q.pulso % 7] ? 0 : 0.8 }
    if (q.lectura === 'grieta') return { tenue: c.duda ? 0 : 0.8, realce: c.duda ? 0.4 : 0 }
    if (q.lectura === 'grosor') return { tenue: c.gb > 25 ? 0 : 0.7 }
    return {}
  }
  const tramos = zonas.map((z, i) => {
    const h = Math.max(20, (suma(z.capas) / mayor) * alto)
    const cx = r.x + margen + paso * (i + 0.5)
    apilar(piezas, z.capas, cx, base - h, w, h, { minimo: 2.2, mas: filtro })
    rotulos.push({ x: cx, y: base + (i % 2 && paso < 100 ? (estrecho ? 44 : 58) : 26), lado: 'centro', texto: estrecho ? z.nombre.slice(0, 5) + '.' : z.nombre, ...(estrecho ? {} : { sub: tamano(suma(z.capas)) }) })
    return { capas: z.capas, cx, y0: base - h, y1: base }
  })
  const lineas: Linea[] = []
  if (q.lectura === 'profundidad') for (const f of FECHAS) {
    const puntos: Linea['puntos'] = []
    for (const z of tramos) {
      // La altura de esa fecha en la columna, entre la capa anterior y la siguiente.
      const i = z.capas.findIndex((c) => c.dias > f.d)
      const y = i < 0 ? z.y1 : piezas[z.capas[i]!.id]!.y
      puntos.push({ x: z.cx - w / 2 - 3, y }, { x: z.cx + w / 2 + 3, y })
    }
    lineas.push({ puntos: puntos.flatMap((a, i) => { const b = puntos[i + 1]; return b ? Array.from({ length: 6 }, (_, k) => { const u = k / 6; const s = u * u * (3 - 2 * u); return { x: a.x + (b.x - a.x) * u, y: a.y + (b.y - a.y) * s } }) : [a] }), trazo: true })
    rotulos.push({ x: r.x + margen - 6, y: puntos[0]!.y, lado: 'izq', texto: f.t })
  }
  if (q.lectura === 'grosor') for (const n of ['Compilación de 9 proyectos Rust', 'Biblioteca de fotos', 'Órbita Cero']) {
    const c = CAPAS.find((x) => x.nombre === n)!
    const m = piezas[c.id]!
    lineas.push({ puntos: [{ x: m.cx + w / 2 + 8, y: m.y + 4 }, { x: m.cx + w / 2 + 8, y: m.y + m.h }] })
    rotulos.push({ x: m.cx, y: m.y - 14, lado: 'centro', texto: tamano(c.gb), fuerte: true })
  }
  return { piezas, rotulos, lineas }
}

/** Una capa sale del testigo, crece y se abre para contar qué es. */
export const ficha: Pose<{ capa: number }> = ({ r, W, q }) => {
  const piezas = vacio()
  const estrecho = W < 900
  const w = estrecho ? 46 : 74
  const cx = r.x + (estrecho ? 34 : r.w * 0.16)
  const resto = POR_EDAD.filter((c) => c.id !== q.capa)
  apilar(piezas, resto, cx, r.y, w, r.h, { minimo: 2, mas: () => ({ tenue: 0.5 }) })
  const W2 = Math.min(r.w * (estrecho ? 0.56 : 0.52), 300)
  const h = Math.min(r.h * 0.42, 190)
  piezas[q.capa] = { cx: r.x + r.w * (estrecho ? 0.62 : 0.62), y: r.y + (r.h - h) / 2, w: W2, h, abre: 0.75 }
  return { piezas }
}

/** «Necesito N GB»: lo elegido forma una segunda columna y después baja a la papelera. */
export const reunion: Pose<{ elegidas: number[]; meta: number; estado: 'propuesta' | 'movido' }> = ({ r, W, q }) => {
  const piezas = vacio()
  const estrecho = W < 900
  const w = Math.min(r.w * 0.27, 150)
  const van = q.elegidas.map((id) => CAPAS[id]!)
  const quedan = POR_EDAD.filter((c) => !q.elegidas.includes(c.id))
  const base = r.y + r.h - 34
  const alto = (r.h - 70) * (suma(quedan) / TOTAL)
  apilar(piezas, quedan, r.x + r.w * (estrecho ? 0.2 : 0.22), base - alto, w, alto, { minimo: 1.8 })
  const cx = r.x + r.w * (estrecho ? 0.64 : 0.66)
  const total = suma(van)
  const tope = Math.max(q.meta, total)
  const util = (r.h - 70) * (q.estado === 'movido' ? 0.36 : 0.78)
  const h2 = (total / (tope || 1)) * util
  apilar(piezas, [...van].reverse(), cx, base - h2, w * (q.estado === 'movido' ? 1.15 : 1), h2, { minimo: 3, hueco: q.estado === 'movido' ? 0 : 3 })
  const y = base - (q.meta / (tope || 1)) * util
  const L = w * 0.9
  const caja: Linea[] = q.estado === 'movido'
    ? [{ puntos: [{ x: cx - L, y: base - util - 20 }, { x: cx - L, y: base + 22 }, { x: cx + L, y: base + 22 }, { x: cx + L, y: base - util - 20 }] }]
    : [{ puntos: [{ x: cx - L, y }, { x: cx + L, y }], trazo: true }]
  const cuadro: Cuadro = {
    piezas, lineas: caja,
    rotulos: q.estado === 'movido'
      ? [{ x: cx, y: base - util - 40, lado: 'centro', texto: 'Papelera', sub: `${tamano(total)} · se puede deshacer`, fuerte: true }]
      : [{ x: cx, y: y - 44, lado: 'centro', texto: `Lo que pides: ${tamano(q.meta)}`, fuerte: true }],
  }
  return cuadro
}

/** Entre escena y escena, el testigo se recoge en el borde y marca la profundidad. */
export const varilla: Pose = ({ W, H }) => {
  const piezas = vacio()
  const w = W < 1000 ? 7 : 16
  apilar(piezas, POR_EDAD, W - w / 2 - (W < 1000 ? 2 : 14), H * 0.12, w, H * 0.72, { minimo: 2 })
  return { piezas }
}

/** El final: las siete columnas guardadas en su caja. */
export const almacen: Pose = ({ r }) => {
  const piezas = vacio()
  const paso = r.w / 7
  ZONAS.forEach((z, i) => {
    const h = r.h * (0.5 + 0.42 * Math.min(1, suma(deZona(z.id)) / 90))
    apilar(piezas, deZona(z.id), r.x + paso * (i + 0.5), r.y + r.h - h, Math.min(paso * 0.74, 110), h - 10, { minimo: 3 })
  })
  return { piezas }
}
