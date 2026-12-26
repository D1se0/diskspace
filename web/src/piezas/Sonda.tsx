import { useEffect, useRef, useState, type CSSProperties } from 'react'

const COLOR: Record<string, string> = { luz: '#e4e9e7', noche: '#46585a', azufre: '#d9b81c', agua: '#c9dfdd', cinabrio: '#a93522', azur: '#2f62b5', verde: '#1e8263', basalto: '#5a666b' }
const EDADES = ['hoy', '1 mes', '3 meses', '6 meses', '9 meses', '1 año', '18 meses', '2 años', '3 años', '4 años', '5 años', '6 años', 'más de 6 años']

/** Dónde estás y a dónde puedes ir. En la portada, además, a qué profundidad. */
export function Sonda({ secciones, edades = false }: { secciones: [string, string, string][]; edades?: boolean }) {
  const [abierta, setAbierta] = useState(false)
  const [n, setN] = useState(0)
  const ref = useRef<HTMLDivElement>(null)
  useEffect(() => {
    let pedido = 0
    const mirar = () => {
      pedido = 0
      let k = 0
      secciones.forEach(([id], i) => { const e = document.getElementById(id); if (e && e.getBoundingClientRect().top < innerHeight * 0.5) k = i })
      setN(k)
    }
    const alMover = () => { pedido ||= requestAnimationFrame(mirar) }
    const fuera = (e: Event) => { if (!ref.current?.contains(e.target as Node)) setAbierta(false) }
    mirar()
    addEventListener('scroll', alMover, { passive: true })
    addEventListener('pointerdown', fuera)
    return () => { removeEventListener('scroll', alMover); removeEventListener('pointerdown', fuera); cancelAnimationFrame(pedido) }
  }, [secciones])
  return (
    <nav className="sonda" ref={ref} aria-label="Índice de la página" onKeyDown={(e) => { if (e.key === 'Escape') { setAbierta(false); ref.current?.querySelector('button')?.focus() } }}>
      {abierta && <ol id="sonda-lista">{secciones.map(([id, nombre, tono], i) => <li key={id}><a href={`#${id}`} aria-current={i === n ? 'true' : undefined} style={{ '--c': COLOR[tono] } as CSSProperties} onClick={() => setAbierta(false)}>{nombre}</a></li>)}</ol>}
      <button type="button" aria-expanded={abierta} onClick={() => setAbierta(!abierta)}>
        <svg viewBox="0 0 13 24" aria-hidden="true"><path d={`M1 1h11M6.5 1v${8 + (n / Math.max(1, secciones.length - 1)) * 9}m-4 0h8l-4 5z`} fill="currentColor" stroke="currentColor" strokeWidth="1.6" /></svg>
        <span className="donde"><span className="oculto">Índice. Estás en: </span>{secciones[n]![1]}{edades && <span aria-hidden="true"> · {EDADES[Math.min(n, 12)]}</span>}</span>
      </button>
    </nav>
  )
}
