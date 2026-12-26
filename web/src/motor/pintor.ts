import { MINERALES, type Mineral, type Veredicto } from '../datos/disco'

export type Textura = Veredicto | 'sedimento'
export const azar = (semilla: number): (() => number) => {
  let a = (semilla * 2654435761) >>> 0
  return () => {
    a = (a + 0x6d2b79f5) >>> 0
    let t = Math.imul(a ^ (a >>> 15), 1 | a)
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296
  }
}
export function mezcla(a: string, b: string, t: number): string {
  const v = (c: string) => [1, 3, 5].map((i) => parseInt(c.slice(i, i + 2), 16))
  const [x, y] = [v(a), v(b)]
  return '#' + x.map((n, i) => Math.round(n + (y[i]! - n) * t).toString(16).padStart(2, '0')).join('')
}

const LADO = 240
const losetas = new Map<string, HTMLCanvasElement>()

/** Loseta repetible de cada textura: el mismo dibujo que en la app. */
function loseta(tx: Textura, mineral: Mineral): HTMLCanvasElement {
  const clave = `${tx}|${mineral}`
  const hecha = losetas.get(clave)
  if (hecha) return hecha
  const c = document.createElement('canvas')
  c.width = c.height = LADO
  const g = c.getContext('2d')!
  const base = MINERALES[mineral]
  const [claro, hondo] = [mezcla(base, '#ffffff', 0.42), mezcla(base, '#0b1416', 0.45)]
  const r = azar(tx.length * 97 + 13)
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
  const llenar = (color: string) => { g.fillStyle = color; g.fillRect(0, 0, LADO, LADO) }
  if (tx === 'listo') {
    llenar(mezcla(base, '#ffffff', 0.36))
    for (let i = 0; i < 2600; i++) {
      g.fillStyle = r() < 0.62 ? hondo : '#ffffff'
      g.globalAlpha = 0.28 + r() * 0.5
      const d = 0.7 + r() * 1.1
      g.fillRect(r() * LADO, r() * LADO, d, d)
    }
  } else if (tx === 'regenerable') {
    llenar(mezcla(base, '#0b1416', 0.3))
    const celda = 15
    for (let fy = 0; fy < 16; fy++) for (let fx = 0; fx < 16; fx++) {
      const [x, y] = [((fx + (fy % 2) * 0.5 + 0.2 + r() * 0.5) * celda) % LADO, (fy + 0.25 + r() * 0.5) * celda]
      const [rx, ry, giro, tono] = [4.2 + r() * 4.2, 3 + r() * 2.6, r() * 1.4 - 0.7, r()]
      g.fillStyle = tono < 0.5 ? mezcla(base, '#ffffff', 0.06 + tono * 0.34) : mezcla(base, '#0b1416', (tono - 0.5) * 0.2)
      for (const dx of [-LADO, 0, LADO]) for (const dy of [-LADO, 0, LADO]) {
        if (Math.abs(x + dx - 120) > 135 || Math.abs(y + dy - 120) > 135) continue
        g.beginPath()
        g.ellipse(x + dx, y + dy, rx, ry, giro, 0, 7)
        g.fill()
      }
    }
  } else if (tx === 'decide-tu') {
    llenar(base)
    for (let i = 0; i < 9; i++) onda((i + r() * 0.6) * (LADO / 9), 5 + r() * 7, i % 3 === 0 ? 2.4 : 1, i % 3 === 0 ? claro : hondo)
  } else if (tx === 'en-uso') {
    llenar(mezcla(base, '#0b1416', 0.16))
    g.strokeStyle = hondo
    g.globalAlpha = 0.55
    for (let i = -LADO; i < LADO; i += 12) {
      g.beginPath()
      g.moveTo(i, LADO); g.lineTo(i + LADO, 0)
      g.moveTo(i + LADO, LADO); g.lineTo(i + LADO * 2, 0)
      g.stroke()
    }
  } else if (tx === 'protegido') {
    llenar(mezcla(mezcla(base, '#3A4347', 0.55), '#0b1416', 0.22))
    g.strokeStyle = '#0b1416'
    g.globalAlpha = 0.6
    g.lineWidth = 1.3
    for (let x = 0.5; x < LADO; x += 16) {
      const y = r() * LADO
      g.beginPath()
      g.moveTo(x, 0); g.lineTo(x, LADO)
      for (const o of [0, LADO / 2]) { const yy = (y + o) % LADO; g.moveTo(x, yy); g.lineTo(x + 8, yy + 4); g.lineTo(x + 16, yy) }
      g.stroke()
    }
  } else {
    llenar('#8E9B9A')
    for (let y = 1; y < LADO; y += 3) onda(y, 0.5, 0.8, '#6d7a7a')
  }
  losetas.set(clave, c)
  return c
}

let sombra: HTMLCanvasElement | null = null
function luz(): HTMLCanvasElement {
  if (sombra) return sombra
  sombra = document.createElement('canvas')
  sombra.width = 256
  sombra.height = 1
  const g = sombra.getContext('2d')!
  const s = g.createLinearGradient(0, 0, 256, 0)
  s.addColorStop(0, 'rgba(8,16,18,.62)')
  s.addColorStop(0.14, 'rgba(8,16,18,.16)')
  s.addColorStop(0.31, 'rgba(255,255,255,.26)')
  s.addColorStop(0.44, 'rgba(255,255,255,.04)')
  s.addColorStop(0.72, 'rgba(8,16,18,.14)')
  s.addColorStop(1, 'rgba(8,16,18,.7)')
  g.fillStyle = s
  g.fillRect(0, 0, 256, 1)
  return sombra
}

/** Inclinación con que se mira el testigo: cuánto se aplastan sus bases. */
export const VISTA = 0.19
/** Ondulación de los estratos. Común a todas las capas, para que encajen siempre. */
const ondula = (th: number, radio: number) => (Math.sin(th * 2 + 0.7) * 0.6 + Math.sin(th * 5 + 2.1) * 0.25 + Math.sin(th * 9) * 0.1) * Math.min(4.5, radio * 0.034)

export interface Pieza {
  cx: number; y: number; w: number; h: number; giro: number; textura: Textura; mineral: Mineral
  tapa: boolean; duda?: boolean; tenue?: number; fondo?: string; realce?: number; semilla: number; tiras?: number
}

/** Un trozo de cilindro: se proyecta la textura por tiras, y por eso puede girar. */
export function pintarPieza(g: CanvasRenderingContext2D, p: Pieza): void {
  const R = p.w / 2
  if (R < 1 || p.h < 0.25) return
  const ry = R * VISTA
  const base = MINERALES[p.mineral]
  const N = R > 60 ? 36 : R > 22 ? 22 : 12
  const borde = (i: number) => { const f = -Math.PI / 2 + (i / N) * Math.PI; return { x: p.cx + Math.sin(f) * R, d: Math.cos(f) * ry + ondula(f + p.giro, R) } }
  const cuerpo = () => {
    g.beginPath()
    for (let i = 0; i <= N; i++) { const b = borde(i); g.lineTo(b.x, p.y + b.d) }
    for (let i = N; i >= 0; i--) { const b = borde(i); g.lineTo(b.x, p.y + p.h + b.d + 0.6) }
    g.closePath()
  }
  if (p.tapa && R > 5) {
    g.beginPath()
    for (let i = 0; i <= N; i++) { const b = borde(i); g.lineTo(b.x, p.y + b.d) }
    for (let i = N; i >= 0; i--) {
      const f = -Math.PI / 2 + (i / N) * Math.PI
      g.lineTo(p.cx + Math.sin(f) * R, p.y - Math.cos(f) * ry + ondula(Math.PI - f + p.giro, R))
    }
    g.closePath()
    g.fillStyle = mezcla(base, p.textura === 'protegido' ? '#0b1416' : '#ffffff', p.textura === 'protegido' ? 0.35 : 0.3)
    g.fill()
    g.lineWidth = 1
    g.strokeStyle = 'rgba(11,20,22,.45)'
    g.stroke()
    if (R > 26) for (const k of [0.72, 0.42]) { g.beginPath(); g.ellipse(p.cx, p.y + ondula(p.giro, R) * 0.3, R * k, ry * k, 0, 0, 7); g.globalAlpha *= 0.4; g.stroke(); g.globalAlpha /= 0.4 }
  }
  g.save()
  cuerpo()
  if (p.h < 2.2) {
    g.fillStyle = mezcla(base, '#0b1416', 0.15)
    g.fill()
  } else {
    g.clip()
    const lo = loseta(p.textura, p.mineral)
    const M = p.tiras ?? (R > 60 ? 30 : R > 22 ? 18 : 9)
    const dth = Math.PI / M
    const du = Math.min(LADO, Math.max(1, dth * R))
    const v0 = (p.semilla * 61) % LADO
    for (let i = 0; i < M; i++) {
      const th = -Math.PI / 2 + i * dth
      const [x0, x1] = [p.cx + Math.sin(th) * R, p.cx + Math.sin(th + dth) * R]
      const u = ((((th + p.giro) * R + p.semilla * 37) % LADO) + LADO) % LADO
      const su = Math.min(u, LADO - du)
      const caida = Math.cos(th + dth / 2) * ry - 8
      for (let y = 0, v = v0; y < p.h + 18;) {
        const t = Math.min(LADO - v, p.h + 18 - y)
        g.drawImage(lo, su, v, du, t, x0, p.y + caida + y, x1 - x0 + 0.7, t)
        y += t
        v = 0
      }
    }
    if (p.textura === 'en-uso' && p.h > 14 && R > 12) {
      // Pernos: lo que está sujeto a algo. Giran con el testigo.
      const n = Math.max(1, Math.floor(p.h / 40))
      for (let k = 0; k < 6; k++) {
        const f = (k * Math.PI) / 3 + p.giro * -1
        const c = Math.cos(f)
        if (c < 0.12) continue
        for (let j = 0; j < n; j++) {
          g.beginPath()
          g.ellipse(p.cx + Math.sin(f) * R, p.y + ((j + 0.5) / n) * p.h + c * ry, 4 * c, 4, 0, 0, 7)
          g.fillStyle = '#D5DDDB'
          g.fill()
          g.lineWidth = 1.1
          g.strokeStyle = '#0F1A1C'
          g.stroke()
        }
      }
    }
    g.drawImage(luz(), p.cx - R, p.y - 10, p.w, p.h + ry + 24)
    if (p.duda && p.h > 7) {
      const r = azar(p.semilla + 5)
      g.beginPath()
      let [x, y] = [p.cx + R, p.y + p.h * 0.5 + 2]
      g.moveTo(x, y)
      while (x > p.cx + R * 0.2) { x -= 4 + r() * 7; y += (r() - 0.45) * Math.min(12, p.h * 0.4); g.lineTo(x, y) }
      g.lineWidth = 3.4; g.strokeStyle = 'rgba(255,255,255,.75)'; g.stroke()
      g.lineWidth = 1.6; g.strokeStyle = '#0B1416'; g.stroke()
    }
  }
  if (p.tenue && p.tenue > 0.01 && p.fondo) {
    g.globalAlpha *= Math.min(1, p.tenue)
    g.fillStyle = p.fondo
    g.fillRect(p.cx - R - 2, p.y - 12, p.w + 4, p.h + ry + 26)
  }
  g.restore()
  if (p.h >= 2.2) {
    cuerpo()
    const re = p.realce ?? 0
    g.lineWidth = 1 + re * 2
    g.strokeStyle = re > 0.5 ? '#ffffff' : 'rgba(11,20,22,.5)'
    if (p.tenue) g.globalAlpha *= 1 - p.tenue * 0.7
    g.stroke()
    if (p.tenue) g.globalAlpha /= 1 - p.tenue * 0.7
  }
}
