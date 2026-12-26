import { useEffect, useRef, useState } from 'react'
import { CAPAS, MINERALES, miles } from '../datos/disco'
import { azar } from '../motor/pintor'
import { Boton, Titulo } from './base'

const SEGUNDOS = 3.8
const HILOS = 16
/** Un millón de puntos, uno por archivo. Se rellenan en lo que tardó de verdad. */
export function Millon() {
  const ref = useRef<HTMLCanvasElement>(null)
  const [n, setN] = useState(0)
  const [corre, setCorre] = useState(false)
  const parar = useRef<() => void>(() => {})
  useEffect(() => {
    // La primera lectura empieza sola, cuando el campo se ve.
    const o = new IntersectionObserver((e) => { if (e.some((x) => x.isIntersecting)) { o.disconnect(); leer() } }, { threshold: 0.45 })
    o.observe(ref.current!)
    return () => { o.disconnect(); parar.current() }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [])
  const leer = () => {
    parar.current()
    const c = ref.current!
    c.width = c.height = 1000
    const g = c.getContext('2d')!
    g.clearRect(0, 0, 1000, 1000)
    const colores = CAPAS.map((x) => [1, 3, 5].map((i) => parseInt(MINERALES[x.mineral].slice(i, i + 2), 16)))
    // A cada archivo, el color de su capa. Van seguidos, como en el disco.
    const de = new Uint8Array(1_000_000)
    let k = 0
    for (const x of CAPAS) { de.fill(x.id, k, k + x.archivos); k += x.archivos }
    const im = g.createImageData(1000, 1000)
    const px = new Uint32Array(im.data.buffer)
    const r = azar(3)
    let hechas = 0
    const hasta = (col: number) => {
      for (let h = 0; h < HILOS; h++) {
        const [y0, y1] = [Math.floor((h * 1000) / HILOS), Math.floor(((h + 1) * 1000) / HILOS)]
        for (let x = hechas; x < col; x++) for (let y = y0; y < y1; y++) {
          const q = colores[de[y * 1000 + x]!]!
          const l = 0.72 + r() * 0.6
          px[y * 1000 + x] = 0xff000000 | (Math.min(255, q[2]! * l) << 16) | (Math.min(255, q[1]! * l) << 8) | Math.min(255, q[0]! * l)
        }
      }
      g.putImageData(im, 0, 0, hechas, 0, col - hechas, 1000)
      hechas = col
      setN(col * 1000)
    }
    if (matchMedia('(prefers-reduced-motion: reduce)').matches) { hasta(1000); return }
    setCorre(true)
    const t0 = performance.now()
    let id = 0
    const paso = () => {
      const f = Math.min(1, (performance.now() - t0) / 1000 / SEGUNDOS)
      hasta(Math.round(f * 1000))
      if (f < 1) id = requestAnimationFrame(paso)
      else setCorre(false)
    }
    id = requestAnimationFrame(paso)
    parar.current = () => cancelAnimationFrame(id)
  }
  return (
    <div className="millon">
      <div>
        <Titulo>Un millón de archivos, a tiempo real</Titulo>
        <p>Cada punto es un archivo. Dieciséis hilos leen a la vez y la animación dura lo que tardó de verdad: 3,8 segundos, sin nada en la memoria del sistema.</p>
        <p className="cuenta" aria-hidden="true">{miles(n)}</p>
        <Boton alPulsar={leer} disabled={corre}>{corre ? 'Leyendo…' : n ? 'Leer otra vez' : 'Leer el disco'}</Boton>
        <p className="tenue" style={{ marginTop: 30 }}>{n === 1_000_000 ? 'La franja verde que ocupa media imagen son dependencias de Node: 512.700 archivos para 24,6 GB.' : 'Medido en una máquina virtual con 8 procesadores y ext4. En otros equipos será distinto.'}</p>
        <div className="rueda" tabIndex={0} role="region" aria-label="Medidas">
          <table className="tabla">
            <thead><tr><th>Un millón de archivos</th><th>Objetivo</th><th>Medido</th></tr></thead>
            <tbody>
              <tr><th scope="row">Primeros resultados</th><td>1 s</td><td>1 a 4 ms</td></tr>
              <tr><th scope="row">En frío</th><td>60 s</td><td>3,4 a 4,2 s</td></tr>
              <tr><th scope="row">En caliente</th><td>60 s</td><td>1,3 s</td></tr>
              <tr><th scope="row">Memoria</th><td>600 MB</td><td>50 MB</td></tr>
              <tr><th scope="row">Arranque de la app</th><td>2 s</td><td>1,4 a 4,7 s: no siempre se cumple</td></tr>
            </tbody>
          </table>
        </div>
      </div>
      <canvas ref={ref} className="campo" width={1000} height={1000} role="img" aria-label="Campo de un millón de puntos, coloreados según el tipo de contenido de cada archivo" />
    </div>
  )
}
