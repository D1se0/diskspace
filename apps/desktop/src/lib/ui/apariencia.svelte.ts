/** La misma condición que usan las hojas de estilo. */
const ESTRECHA = matchMedia('(max-width: 760px), (max-height: 460px)')
/** Chromium suma la ampliación a `devicePixelRatio`; WebKit no. */
const LA_SUMA = navigator.userAgent.includes('Chrome/')
const densidad = (factor: number) => Math.min(4, (window.devicePixelRatio || 1) * (LA_SUMA ? 1 : factor))

/** Avisa a los lienzos de que cambió el tema, el contraste o la densidad. */
class Apariencia {
  version = $state(0)
  /** Ampliación del texto, 1 si no hay. */
  private ampliado = 1
  dpr = $state(densidad(1))
  /** Con el texto grande o la ventana pequeña, todo va en una columna que se desplaza. */
  estrecha = $state(ESTRECHA.matches)
  reducido = $state(matchMedia('(prefers-reduced-motion: reduce)').matches)

  constructor() {
    matchMedia('(prefers-reduced-motion: reduce)').addEventListener('change', (e) => (this.reducido = e.matches))
    matchMedia('(forced-colors: active)').addEventListener('change', () => this.version++)
    ESTRECHA.addEventListener('change', (e) => (this.estrecha = e.matches))
    window.addEventListener('resize', () => (this.dpr = densidad(this.ampliado)))
  }

  ampliar(factor: number): void {
    this.ampliado = factor
    this.dpr = densidad(factor)
  }
}
export const apariencia = new Apariencia()
