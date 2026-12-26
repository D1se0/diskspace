/** Si lo último que se usó fue el teclado. */
let teclado = false
addEventListener('keydown', (e) => { if (!['Control', 'Meta', 'Shift', 'Alt'].includes(e.key)) teclado = true }, true)
addEventListener('pointerdown', () => (teclado = false), true)

export const conTeclado = (): boolean => teclado
const perdido = (): boolean => !document.activeElement || document.activeElement === document.body

/** Lleva el foco a lo que acaba de pasar cuando el botón pulsado ya no existe. */
export function recoger(): void {
  if (!perdido()) return
  const d = document.querySelector<HTMLElement>('main [data-llegada]') ?? document.querySelector<HTMLElement>('main h1')
  d?.focus({ preventScroll: true })
}

/** Con el teclado, el foco entra en el panel que se abre y vuelve al cerrarlo. */
export function entrar(titulo: HTMLElement): () => void {
  const antes = document.activeElement as HTMLElement | null
  if (!teclado) return () => {}
  titulo.focus({ preventScroll: true })
  return () => queueMicrotask(() => { if (perdido() && antes?.isConnected) antes.focus({ preventScroll: true }) })
}
