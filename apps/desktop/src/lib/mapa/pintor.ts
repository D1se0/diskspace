import type { Veredicto } from '../contrato/Veredicto'
import { MINERALES, type Mineral } from './minerales'
import type { Rect } from './geometria'

export type Textura = Veredicto | 'sedimento'
export interface Paleta { fondo: string; superficie: string; tinta: string; tenue: string; oscuro: boolean; contraste: boolean }

export function azar(semilla: number): () => number {
  let a = (semilla * 2654435761) >>> 0
  return () => {
    a = (a + 0x6d2b79f5) >>> 0
    let t = Math.imul(a ^ (a >>> 15), 1 | a)
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296
  }
}
export function semillaDe(clave: string): number {
  let h = 2166136261
  for (let i = 0; i < clave.length; i++) h = Math.imul(h ^ clave.charCodeAt(i), 16777619)
  return h >>> 0
}
const hex = (c: string): [number, number, number] => [1, 3, 5].map((i) => parseInt(c.slice(i, i + 2), 16)) as [number, number, number]
export function mezcla(a: string, b: string, t: number): string {
  const [x, y] = [hex(a), hex(b)]
  return '#' + x.map((v, i) => Math.round(v + (y[i]! - v) * t).toString(16).padStart(2, '0')).join('')
}

const LADO = 240
const losetas = new Map<string, HTMLCanvasElement>()

/** Loseta repetible de cada textura. La semilla fija el dibujo para siempre. */
function loseta(tx: Textura, mineral: Mineral, p: Paleta, dpr: number): HTMLCanvasElement {
  const clave = `${tx}|${mineral}|${p.oscuro}|${p.contraste}|${p.fondo}|${dpr}`
  const hecha = losetas.get(clave)
  if (hecha) return hecha
  const lienzo = document.createElement('canvas')
  lienzo.width = lienzo.height = LADO * dpr
  const g = lienzo.getContext('2d')!
  g.scale(dpr, dpr)
  const base = p.contraste ? p.fondo : MINERALES[mineral]
  const claro = p.contraste ? p.tinta : mezcla(base, '#ffffff', 0.42)
  const hondo = p.contraste ? p.tinta : mezcla(base, '#0b1416', 0.45)
  const r = azar(semillaDe(tx))
  // Dibuja también en los bordes opuestos para que la loseta no tenga costura.
  const repetido = (x: number, y: number, m: number, f: (x: number, y: number) => void) => {
    for (const dx of [0, x < m ? LADO : x > LADO - m ? -LADO : 0]) for (const dy of [0, y < m ? LADO : y > LADO - m ? -LADO : 0]) {
      f(x + dx, y + dy)
      if (dx === 0 && dy === 0 && x >= m && x <= LADO - m && y >= m && y <= LADO - m) return
    }
  }
  const onda = (y0: number, amp: number, ancho: number, color: string) => {
    const [f1, f2, k] = [r() * 6.28, r() * 6.28, 1 + Math.floor(r() * 2)]
    for (const dy of [-LADO, 0, LADO]) {
      g.beginPath()
      for (let x = -4; x <= LADO + 4; x += 4) {
        const a = (x / LADO) * Math.PI * 2
        g.lineTo(x, y0 + dy + Math.sin(a * k + f1) * amp + Math.sin(a * 3 + f2) * amp * 0.3)
      }
      g.lineWidth = ancho
      g.strokeStyle = color
      g.stroke()
    }
  }
  g.fillStyle = base
  if (tx === 'listo') {
    g.fillStyle = p.contraste ? base : mezcla(base, '#ffffff', 0.36)
    g.fillRect(0, 0, LADO, LADO)
    const n = p.contraste ? 700 : 2600
    for (let i = 0; i < n; i++) {
      g.fillStyle = r() < 0.62 ? hondo : p.contraste ? p.tinta : '#ffffff'
      g.globalAlpha = p.contraste ? 1 : 0.28 + r() * 0.5
      const d = 0.7 + r() * 1.1
      g.fillRect(r() * LADO, r() * LADO, d, d)
    }
  } else if (tx === 'regenerable') {
    g.fillStyle = p.contraste ? base : mezcla(base, '#0b1416', 0.3)
    g.fillRect(0, 0, LADO, LADO)
    const celda = 15
    for (let fy = 0; fy < LADO / celda; fy++) for (let fx = 0; fx < LADO / celda; fx++) {
      const x = (fx + (fy % 2) * 0.5 + 0.2 + r() * 0.5) * celda
      const y = (fy + 0.25 + r() * 0.5) * celda
      const [rx, ry, giro, tono] = [4.2 + r() * 4.2, 3 + r() * 2.6, r() * 1.4 - 0.7, r()]
      repetido(x % LADO, y, 12, (cx, cy) => {
        g.beginPath()
        g.ellipse(cx, cy, rx, ry, giro, 0, 7)
        if (p.contraste) {
          g.strokeStyle = p.tinta
          g.stroke()
        } else {
          g.fillStyle = tono < 0.5 ? mezcla(base, '#ffffff', 0.06 + tono * 0.34) : mezcla(base, '#0b1416', (tono - 0.5) * 0.2)
          g.fill()
        }
      })
    }
  } else if (tx === 'decide-tu') {
    g.fillRect(0, 0, LADO, LADO)
    for (let i = 0; i < 9; i++) onda((i + r() * 0.6) * (LADO / 9), 5 + r() * 7, i % 3 === 0 ? 2.4 : 1, i % 3 === 0 ? claro : hondo)
  } else if (tx === 'en-uso') {
    g.fillStyle = p.contraste ? base : mezcla(base, '#0b1416', 0.16)
    g.fillRect(0, 0, LADO, LADO)
    g.strokeStyle = hondo
    g.globalAlpha = p.contraste ? 1 : 0.55
    for (let i = -LADO; i < LADO; i += 12) {
      g.beginPath()
      g.moveTo(i, LADO)
      g.lineTo(i + LADO, 0)
      g.moveTo(i + LADO, LADO)
      g.lineTo(i + LADO * 2, 0)
      g.stroke()
    }
  } else if (tx === 'protegido') {
    g.fillStyle = p.contraste ? base : mezcla(mezcla(base, '#3A4347', 0.55), '#0b1416', 0.22)
    g.fillRect(0, 0, LADO, LADO)
    // Disyunción columnar del basalto: prismas verticales con juntas alternas.
    g.strokeStyle = p.contraste ? p.tinta : '#0b1416'
    g.globalAlpha = p.contraste ? 1 : 0.6
    g.lineWidth = 1.3
    const c = 16
    for (let i = 0; i < LADO / c; i++) {
      const y = r() * LADO
      const x = i * c + 0.5
      g.beginPath()
      g.moveTo(x, 0)
      g.lineTo(x, LADO)
      for (const o of [0, LADO / 2]) {
        const yy = (y + o) % LADO
        g.moveTo(x, yy)
        g.lineTo(x + c / 2, yy + 4)
        g.lineTo(x + c, yy)
      }
      g.stroke()
    }
  } else {
    const [a, b] = p.contraste ? [p.fondo, p.tinta] : p.oscuro ? ['#59666A', '#7E8B8E'] : ['#A9B4B3', '#8A9796']
    g.fillStyle = a
    g.fillRect(0, 0, LADO, LADO)
    for (let y = 1; y < LADO; y += 3) onda(y, 0.5, 0.8, b)
  }
  losetas.set(clave, lienzo)
  return lienzo
}

export interface Estilo { textura: Textura; mineral: Mineral; clave: string; eje: 'v' | 'h'; grieta: boolean; hueco: boolean; tapa: boolean; fin: boolean; atenuada: boolean; realce: boolean }

/** Contorno de un tramo: sus dos extremos se curvan como los de un cilindro. */
function contorno(g: CanvasRenderingContext2D, q: Rect, eje: 'v' | 'h', semilla: number, liso: boolean): void {
  const r = azar(semilla)
  const [f1, f2] = [r() * 6.28, r() * 6.28]
  const largo = eje === 'v' ? q.w : q.h
  const flecha = Math.min(eje === 'v' ? 6 : 9, largo * 0.09, (eje === 'v' ? q.h : q.w) * 0.45)
  const rugoso = liso ? 0 : Math.min(1.6, (eje === 'v' ? q.h : q.w) * 0.08)
  const borde = (t: number, ruido: boolean) => Math.sin(Math.PI * t) * flecha + (ruido ? (Math.sin(t * 9 + f1) + Math.sin(t * 21 + f2) * 0.6) * rugoso : 0)
  const N = 14
  g.beginPath()
  for (let i = 0; i <= N; i++) {
    const t = i / N
    if (eje === 'v') g.lineTo(q.x + t * q.w, q.y + borde(t, true))
    else g.lineTo(q.x + borde(t, true), q.y + t * q.h)
  }
  for (let i = N; i >= 0; i--) {
    const t = i / N
    if (eje === 'v') g.lineTo(q.x + t * q.w, q.y + q.h + borde(t, false))
    else g.lineTo(q.x + q.w + borde(t, false), q.y + t * q.h)
  }
  g.closePath()
}

function perno(g: CanvasRenderingContext2D, x: number, y: number, p: Paleta): void {
  g.beginPath()
  g.arc(x, y, 4.2, 0, 7)
  g.fillStyle = p.contraste ? p.fondo : '#D5DDDB'
  g.fill()
  g.lineWidth = 1.2
  g.strokeStyle = p.contraste ? p.tinta : '#0F1A1C'
  g.stroke()
  g.beginPath()
  g.moveTo(x - 2.2, y - 1.2)
  g.lineTo(x + 2.2, y + 1.2)
  g.stroke()
}

export function pintarPieza(g: CanvasRenderingContext2D, caja: Rect, e: Estilo, p: Paleta, dpr: number): void {
  if (caja.w < 0.3 || caja.h < 0.3) return
  // Se prolonga bajo la capa siguiente para que el borde irregular no deje rendijas.
  const bajo = e.fin || e.hueco ? 0 : 3.5
  const q = e.eje === 'v' ? { ...caja, h: caja.h + bajo } : { ...caja, w: caja.w + bajo }
  const semilla = semillaDe(e.clave)
  const alfa = g.globalAlpha
  g.save()
  contorno(g, q, e.eje, semilla, e.tapa)
  if (e.hueco) {
    // La muestra está en la bandeja: queda el hueco hasta confirmar.
    g.fillStyle = p.fondo
    g.fill()
    g.setLineDash([4, 3])
    g.lineWidth = 1.4
    g.strokeStyle = p.tinta
    g.stroke()
    g.restore()
    return
  }
  if (e.atenuada) g.globalAlpha = alfa * 0.22
  const patron = g.createPattern(loseta(e.textura, e.mineral, p, dpr), 'repeat')!
  const r = azar(semilla)
  const giro = e.eje === 'h' && e.textura !== 'listo' && e.textura !== 'regenerable'
  const m = new DOMMatrix().translate(q.x + r() * LADO, (e.eje === 'v' ? q.y : 0) + r() * LADO)
  patron.setTransform((giro ? m.rotate(90) : m).scale(1 / dpr))
  g.fillStyle = patron
  g.fill()
  g.clip()
  if (e.textura === 'en-uso') {
    const [largo, ancho] = e.eje === 'v' ? [q.h, q.w] : [q.w, q.h]
    if (largo >= 15) {
      const n = Math.max(1, Math.floor(largo / 46))
      for (let i = 0; i < n; i++) for (const lado of [0.2, 0.8]) {
        const a = ((i + 0.5) / n) * largo + Math.sin(Math.PI * lado) * 4
        perno(g, e.eje === 'v' ? q.x + lado * ancho : q.x + a, e.eje === 'v' ? q.y + a : q.y + lado * ancho, p)
      }
    }
  }
  if (!p.contraste) {
    const s = e.eje === 'v' ? g.createLinearGradient(q.x, 0, q.x + q.w, 0) : g.createLinearGradient(0, q.y, 0, q.y + q.h)
    s.addColorStop(0, 'rgba(8,16,18,.42)')
    s.addColorStop(0.16, 'rgba(8,16,18,.06)')
    s.addColorStop(0.34, 'rgba(255,255,255,.17)')
    s.addColorStop(0.6, 'rgba(8,16,18,.02)')
    s.addColorStop(1, 'rgba(8,16,18,.5)')
    g.fillStyle = s
    g.fillRect(q.x - 12, q.y - 12, q.w + 24, q.h + 24)
  }
  g.restore()
  g.save()
  if (e.atenuada) g.globalAlpha = alfa * 0.3
  contorno(g, q, e.eje, semilla, e.tapa)
  g.lineWidth = e.realce ? 2.2 : 1.3
  g.strokeStyle = p.contraste || e.realce ? p.tinta : p.oscuro ? 'rgba(232,238,236,.5)' : 'rgba(12,22,24,.62)'
  g.stroke()
  if (e.grieta) {
    const [largo, prof] = e.eje === 'v' ? [q.h, q.w * 0.42] : [q.w, q.h * 0.42]
    if (largo >= 7) {
      let [d, a] = [0, largo * 0.5 + 3]
      const punto = () => (e.eje === 'v' ? ([q.x + q.w - d, q.y + a] as const) : ([q.x + a, q.y + q.h - d] as const))
      g.beginPath()
      g.moveTo(...punto())
      while (d < prof) {
        d += 4 + r() * 6
        a += (r() - 0.5) * Math.min(12, largo * 0.4)
        g.lineTo(...punto())
      }
      g.lineWidth = 3.4
      g.strokeStyle = p.contraste ? p.fondo : 'rgba(255,255,255,.75)'
      g.stroke()
      g.lineWidth = 1.6
      g.strokeStyle = p.contraste ? p.tinta : '#0B1416'
      g.stroke()
    }
  }
  g.restore()
}

/** Colores vigentes, leídos del CSS para que Canvas y DOM no diverjan. */
export function leerPaleta(): Paleta {
  const c = getComputedStyle(document.documentElement)
  const v = (n: string) => c.getPropertyValue(n).trim()
  const contraste = matchMedia('(forced-colors: active)').matches
  if (contraste) {
    const s = document.createElement('span')
    s.style.cssText = 'color:CanvasText;background:Canvas;position:absolute'
    document.body.append(s)
    const k = getComputedStyle(s)
    const pal = { fondo: aHex(k.backgroundColor), superficie: aHex(k.backgroundColor), tinta: aHex(k.color), tenue: aHex(k.color), oscuro: false, contraste }
    s.remove()
    return pal
  }
  return { fondo: v('--fondo'), superficie: v('--superficie'), tinta: v('--tinta'), tenue: v('--tenue'), oscuro: v('--oscuro') === '1', contraste }
}
const aHex = (rgb: string) => '#' + (rgb.match(/\d+/g) ?? ['0', '0', '0']).slice(0, 3).map((x) => Number(x).toString(16).padStart(2, '0')).join('')
