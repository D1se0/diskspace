import { CAPAS, MINERALES } from '../datos/disco'
import { azar, pintarPieza, VISTA } from './pintor'
import { cadaPaso, despertar, quieto, ritmo } from './ritmo'

export interface Meta { cx: number; y: number; w: number; h: number; a?: number; tenue?: number; realce?: number; abre?: number }
export interface Rotulo { pieza?: number; x?: number; y?: number; texto: string; sub?: string; lado?: 'der' | 'izq' | 'centro'; fuerte?: boolean }
export interface Linea { puntos: { x: number; y: number }[]; trazo?: boolean }
export interface Cuadro { piezas: Meta[]; rotulos?: Rotulo[]; lineas?: Linea[] }
export interface Contexto<Q> { r: { x: number; y: number; w: number; h: number }; p: number; W: number; H: number; q: Q; t: number }
export type Pose<Q = unknown> = (c: Contexto<Q>) => Cuadro

interface Registro { seccion: HTMLElement; hueco: HTMLElement; pose: Pose<never>; q: unknown; alPulsar?: (id: number) => void }
interface Vivo { x: number; y: number; w: number; h: number; a: number; tenue: number; realce: number; abre: number; vx: number; vy: number; vw: number; vh: number; k: number }
interface Grano { x: number; y: number; vx: number; vy: number; vida: number; color: string; d: number }

const REPOSO = 9 // segundos sin tocar nada hasta que el testigo deja de girar solo

class Testigo {
  private registros = new Set<Registro>()
  private g: CanvasRenderingContext2D | null = null
  private lienzo: HTMLCanvasElement | null = null
  private vivos: Vivo[] = []
  private granos: Grano[] = []
  private actual: Registro | null = null
  private ancla = { x: 0, y: 0 }
  private giro = 0
  private vgiro = 0.6
  private desde = 0
  private dpr = 1
  private sucio: [number, number, number, number] | null = null
  private ultimaVez = 0
  private raton = { x: -1, y: -1, dentro: false }
  sobre: number | null = null
  alSenalar: ((id: number | null, x: number, y: number) => void) | null = null
  /** Para las pruebas: qué escena manda y dónde está cada pieza. */
  get estado() { return { escena: this.actual?.seccion.id ?? null, piezas: this.vivos.map((v) => ({ x: v.x + this.ancla.x, y: v.y + this.ancla.y, w: v.w, h: v.h, a: v.a })), media: ritmo.media } }

  montar(lienzo: HTMLCanvasElement): () => void {
    this.lienzo = lienzo
    this.g = lienzo.getContext('2d')
    const r = azar(7)
    this.vivos = CAPAS.map(() => ({ x: innerWidth / 2, y: innerHeight * 1.3, w: 20, h: 10, a: 1, tenue: 0, realce: 0, abre: 0, vx: 0, vy: 0, vw: 0, vh: 0, k: 58 + r() * 60 }))
    this.actual = null
    const mover = (e: PointerEvent) => {
      const h = (e.target as Element | null)?.closest?.('[data-hueco]')
      if (h && this.raton.dentro && e.pointerType === 'mouse' && this.sobre !== null) this.vgiro += (e.clientX - this.raton.x) * 0.012
      this.raton = { x: e.clientX, y: e.clientY, dentro: !!h }
      this.toque()
    }
    const pulsar = (e: MouseEvent) => {
      if (!(e.target as Element | null)?.closest?.('[data-hueco]')) return
      const id = this.enPunto(e.clientX, e.clientY)
      if (id !== null) this.actual?.alPulsar?.(id)
    }
    const tocar = (e: PointerEvent) => { if (e.pointerType !== 'mouse') { this.raton = { x: e.clientX, y: e.clientY, dentro: !!(e.target as Element | null)?.closest?.('[data-hueco]') }; this.toque() } }
    addEventListener('pointermove', mover, { passive: true })
    addEventListener('pointerup', tocar, { passive: true })
    addEventListener('click', pulsar)
    const fin = cadaPaso((dt, t) => this.paso(dt, t))
    void document.fonts?.ready.then(despertar)
    return () => { fin(); removeEventListener('pointermove', mover); removeEventListener('pointerup', tocar); removeEventListener('click', pulsar); this.g = null }
  }
  private toque() { this.ultimaVez = performance.now() / 1000; despertar() }

  registrar(r: Registro): () => void {
    this.registros.add(r)
    this.toque()
    return () => { this.registros.delete(r); if (this.actual === r) this.actual = null }
  }
  avisar(): void { this.toque() }

  private enPunto(x: number, y: number): number | null {
    let mejor: number | null = null
    this.vivos.forEach((v, i) => {
      const [cx, cy] = [v.x + this.ancla.x, v.y + this.ancla.y]
      const m = v.h < 8 ? 3 : 0
      if (v.a > 0.5 && Math.abs(x - cx) <= v.w / 2 && y >= cy - m && y <= cy + v.h + m) mejor = i
    })
    return mejor
  }

  private elegir(H: number): Registro | null {
    let r: Registro | null = null
    let d = Infinity
    for (const x of this.registros) {
      const b = x.seccion.getBoundingClientRect()
      const k = b.top <= H * 0.55 && b.bottom > H * 0.55 ? 0 : Math.min(Math.abs(b.top - H * 0.55), Math.abs(b.bottom - H * 0.55))
      if (k < d) { d = k; r = x }
    }
    return r
  }

  private paso(dt: number, t: number): boolean {
    const [g, c] = [this.g, this.lienzo]
    if (!g || !c) return false
    const [W, H] = [document.documentElement.clientWidth, innerHeight]
    // Sin tarjeta gráfica, menos puntos antes que menos fotogramas.
    const dpr = Math.min(devicePixelRatio || 1, ritmo.media > 30 ? 1 : 2)
    if (c.width !== Math.round(W * dpr) || c.height !== Math.round(H * dpr)) {
      c.width = Math.round(W * dpr); c.height = Math.round(H * dpr); this.dpr = dpr; this.sucio = null
    }
    const reg = this.elegir(H)
    if (!reg) return false
    const b = reg.hueco.getBoundingClientRect()
    const s = reg.seccion.getBoundingClientRect()
    const nuevo = reg !== this.actual
    if (nuevo) {
      for (const v of this.vivos) { v.x += this.ancla.x - b.left; v.y += this.ancla.y - b.top }
      this.desde = t
      this.actual = reg
    }
    this.ancla = { x: b.left, y: b.top }
    const p = s.height > H + 4 ? Math.max(0, Math.min(1, -s.top / (s.height - H))) : 0.5
    const cuadro = reg.pose({ r: { x: b.left, y: b.top, w: b.width, h: b.height }, p, W, H, q: reg.q as never, t })
    const calma = quieto()
    let mueve = false
    this.vivos.forEach((v, i) => {
      const m = cuadro.piezas[i]!
      const o = { x: m.cx - b.left, y: m.y - b.top, w: m.w, h: m.h }
      if (calma) Object.assign(v, o, { a: m.a ?? 1, tenue: m.tenue ?? 0, realce: m.realce ?? 0, abre: m.abre ?? 0, vx: 0, vy: 0, vw: 0, vh: 0 })
      else {
        const [k, f] = [v.k, 2 * Math.sqrt(v.k) * 0.86]
        // Dos pasos cortos: el muelle no se dispara aunque falten fotogramas.
        for (let n = 0; n < 2; n++) {
          const d = dt / 2
          v.vx += (k * (o.x - v.x) - f * v.vx) * d; v.x += v.vx * d
          v.vy += (k * (o.y - v.y) - f * v.vy) * d; v.y += v.vy * d
          v.vw += (k * (o.w - v.w) - f * v.vw) * d; v.w += v.vw * d
          v.vh += (k * (o.h - v.h) - f * v.vh) * d; v.h += v.vh * d
        }
        const e = Math.min(1, dt * 8)
        v.a += ((m.a ?? 1) - v.a) * e
        v.tenue += ((m.tenue ?? 0) - v.tenue) * e
        v.realce += (Math.max(m.realce ?? 0, this.sobre === i ? 1 : 0) - v.realce) * e * 1.6
        v.abre += ((m.abre ?? 0) - v.abre) * e
        if (Math.abs(v.vx) + Math.abs(v.vy) + Math.abs(v.vh) > 1.2 || Math.abs((m.tenue ?? 0) - v.tenue) + Math.abs((m.a ?? 1) - v.a) + Math.abs((m.abre ?? 0) - v.abre) > 0.01) mueve = true
        // Al arrancar una capa salta polvo de su propio mineral.
        if (v.w > 30 && Math.abs(v.vx) + Math.abs(v.vy) > 420 && this.granos.length < 160 && (i * 7 + Math.floor(t * 60)) % 9 === 0) {
          const s0 = Math.random()
          this.granos.push({ x: v.x + b.left + (s0 - 0.5) * v.w, y: v.y + b.top + v.h, vx: v.vx * 0.12 + (s0 - 0.5) * 60, vy: -30, vida: 1, color: MINERALES[CAPAS[i]!.mineral], d: 1.5 + s0 * 2.5 })
        }
      }
    })
    const despierto = t - this.ultimaVez < REPOSO
    if (!calma) {
      const libre = despierto && ritmo.media < 40 ? 0.22 : 0
      this.vgiro += (libre + ritmo.vel * 0.0011 - this.vgiro) * Math.min(1, dt * 2.5)
      this.giro += this.vgiro * dt
    }
    this.pintar(cuadro, t, dt, dpr)
    // Lo que hay bajo el puntero.
    const id = this.raton.dentro ? this.enPunto(this.raton.x, this.raton.y) : null
    if (id !== this.sobre || id !== null) { this.sobre = id; this.alSenalar?.(id, this.raton.x, this.raton.y) }
    if (ritmo.vel) { this.ultimaVez = t; if (Math.abs(ritmo.vel) > 150 && matchMedia('(hover: none)').matches) this.raton.dentro = false }
    return !calma && (mueve || nuevo || this.granos.length > 0 || Math.abs(this.vgiro) > 0.02 || t - this.desde < 1.4)
  }

  private pintar(q: Cuadro, t: number, dt: number, dpr: number): void {
    const g = this.g!
    g.setTransform(dpr, 0, 0, dpr, 0, 0)
    if (this.sucio && this.dpr === dpr) g.clearRect(...this.sucio)
    else g.clearRect(0, 0, 1e4, 1e4)
    const H = innerHeight
    const estilo = getComputedStyle(this.actual!.seccion)
    const [fondo, tinta, tenue] = ['--fondo', '--tinta', '--tenue'].map((n) => estilo.getPropertyValue(n).trim()) as [string, string, string]
    const orden = this.vivos.map((v, i) => ({ i, x: v.x + this.ancla.x, y: v.y + this.ancla.y, v })).filter((o) => o.v.a > 0.02 && o.y < H + 40 && o.y + o.v.h > -60)
    // De abajo arriba: cada capa tapa la base de la siguiente.
    orden.sort((a, b) => b.y - a.y)
    let [x0, y0, x1, y1] = [1e4, 1e4, 0, 0]
    const veloz = ritmo.media > 26
    orden.forEach((o, n) => {
      const c = CAPAS[o.i]!
      const { v } = o
      let tapa = true
      for (let j = n + 1; j < orden.length; j++) {
        const u = orden[j]!
        if (Math.abs(u.x - o.x) < 2 && Math.abs(u.v.w - v.w) < 3) { tapa = u.y + u.v.h < o.y - 1.2 || u.v.abre > 0.03; break }
      }
      g.globalAlpha = Math.min(1, v.a)
      const pieza = { cx: o.x, w: v.w, giro: this.giro, textura: c.veredicto, mineral: c.mineral, duda: c.duda, tenue: v.tenue * 0.84, fondo, realce: v.realce, semilla: c.id + 1, ...(veloz ? { tiras: 12 } : {}) }
      if (v.abre > 0.03) {
        const s = v.abre * (v.h * 0.5 + 26)
        pintarPieza(g, { ...pieza, y: o.y + v.h / 2 + s / 2, h: v.h / 2, tapa: true })
        pintarPieza(g, { ...pieza, y: o.y - s / 2, h: v.h / 2, tapa: true })
      } else pintarPieza(g, { ...pieza, y: o.y, h: v.h, tapa })
      const m = v.w * VISTA + 24 + v.abre * v.h
      x0 = Math.min(x0, o.x - v.w / 2 - 6); x1 = Math.max(x1, o.x + v.w / 2 + 6)
      y0 = Math.min(y0, o.y - m); y1 = Math.max(y1, o.y + v.h + m)
    })
    g.globalAlpha = 1
    const suelta = t - this.desde
    const visible = quieto() ? 1 : Math.max(0, Math.min(1, (suelta - 0.55) / 0.45))
    g.globalAlpha = visible
    for (const l of q.lineas ?? []) {
      g.beginPath()
      const lar = quieto() ? 1 : Math.min(1, Math.max(0, (suelta - 0.6) / 0.9))
      const n = Math.max(2, Math.ceil(l.puntos.length * lar))
      l.puntos.slice(0, n).forEach((k) => g.lineTo(k.x, k.y))
      g.setLineDash(l.trazo ? [3, 5] : [])
      g.lineWidth = 1.2
      g.strokeStyle = tenue
      g.stroke()
      for (const k of l.puntos) { x0 = Math.min(x0, k.x - 4); x1 = Math.max(x1, k.x + 4); y0 = Math.min(y0, k.y - 4); y1 = Math.max(y1, k.y + 4) }
    }
    g.setLineDash([])
    let previo = -1e4
    for (const r of [...(q.rotulos ?? [])].map((r) => {
      const v = r.pieza === undefined ? null : this.vivos[r.pieza]!
      const lado = r.lado ?? 'der'
      return { r, lado, v, px: v ? v.x + this.ancla.x + (lado === 'der' ? v.w / 2 : -v.w / 2) : r.x!, py: v ? v.y + this.ancla.y + v.h / 2 + v.w * VISTA * 0.3 : r.y! }
    }).sort((a, b) => a.py - b.py)) {
      const { r: d, v, lado } = r
      let y = r.py
      if (v) { y = Math.max(y, previo + (d.sub ? 40 : 24)); previo = y }
      const s = lado === 'izq' ? -1 : 1
      const x = v ? r.px + s * 30 : r.px
      if (v) {
        g.beginPath(); g.moveTo(r.px + s * 3, r.py); g.lineTo(x - s * 12, y); g.lineTo(x - s * 5, y)
        g.lineWidth = 1.2; g.strokeStyle = tenue; g.stroke()
      }
      g.textAlign = lado === 'centro' ? 'center' : lado === 'izq' ? 'right' : 'left'
      g.fillStyle = tinta
      g.font = `${d.fuerte ? 750 : 600} ${d.fuerte ? 16 : 14}px "Atkinson Hyperlegible Next Variable", sans-serif`
      g.fillText(d.texto, x, y + 4)
      const an = g.measureText(d.texto).width + 60
      if (d.sub) { g.fillStyle = tenue; g.font = '450 13px "Atkinson Hyperlegible Next Variable", sans-serif'; g.fillText(d.sub, x, y + 21) }
      x0 = Math.min(x0, x - an); x1 = Math.max(x1, x + an); y0 = Math.min(y0, y - 24, r.py - 4); y1 = Math.max(y1, y + 30)
    }
    g.globalAlpha = 1
    for (const k of this.granos) {
      k.vy += 520 * dt; k.x += k.vx * dt; k.y += k.vy * dt; k.vida -= dt * 1.1
      g.globalAlpha = Math.max(0, k.vida)
      g.fillStyle = k.color
      g.fillRect(k.x, k.y, k.d, k.d)
      x0 = Math.min(x0, k.x - 8); x1 = Math.max(x1, k.x + 8); y0 = Math.min(y0, k.y - 8); y1 = Math.max(y1, k.y + 14)
    }
    this.granos = this.granos.filter((k) => k.vida > 0 && k.y < H + 20)
    g.globalAlpha = 1
    this.sucio = x1 > x0 ? [x0 - 4, y0 - 4, x1 - x0 + 8, y1 - y0 + 8] : null
    this.dpr = dpr
  }
}
export const testigo = new Testigo()
