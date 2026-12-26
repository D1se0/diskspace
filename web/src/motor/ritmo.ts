/** Un único bucle de animación para toda la página, que se duerme cuando nadie lo necesita. */
type Paso = (dt: number, t: number) => boolean
const pasos = new Set<Paso>()
let pedido = 0
let antes = 0

export const ritmo = { y: 0, vel: 0, media: 16 }

function latido(t: number): void {
  pedido = 0
  const dt = Math.min(0.05, antes ? (t - antes) / 1000 : 0.016)
  if (antes && t - antes < 200) ritmo.media += (t - antes - ritmo.media) * 0.06
  antes = t
  const y = scrollY
  const v = (y - ritmo.y) / Math.max(dt, 0.001)
  ritmo.y = y
  ritmo.vel += (v - ritmo.vel) * Math.min(1, dt * 9)
  if (Math.abs(ritmo.vel) < 2) ritmo.vel = 0
  let sigue = ritmo.vel !== 0
  for (const p of pasos) if (p(dt, t / 1000)) sigue = true
  if (sigue && !document.hidden) pedido = requestAnimationFrame(latido)
  else antes = 0
}
export function despertar(): void {
  if (!pedido && typeof requestAnimationFrame === 'function') pedido = requestAnimationFrame(latido)
}
/** `paso` devuelve si necesita otro fotograma. */
export function cadaPaso(paso: Paso): () => void {
  if (!pasos.size) {
    addEventListener('scroll', despertar, { passive: true })
    addEventListener('resize', despertar)
    document.addEventListener('visibilitychange', despertar)
  }
  pasos.add(paso)
  despertar()
  return () => void pasos.delete(paso)
}
export const quieto = (): boolean => typeof matchMedia === 'function' && matchMedia('(prefers-reduced-motion: reduce)').matches
