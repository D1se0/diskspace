import { useEffect, useLayoutEffect, useRef, useState, type CSSProperties, type ReactNode, type RefObject } from 'react'
import type { Mineral } from '../datos/disco'
import { MINERALES, tamano, edad, CAPAS, NOMBRE_VEREDICTO } from '../datos/disco'
import { pintarPieza, type Textura } from '../motor/pintor'
import { cadaPaso, quieto, ritmo } from '../motor/ritmo'
import { testigo, type Pose } from '../motor/testigo'
import { varilla } from '../motor/escenas'

export const BASE = import.meta.env.BASE_URL
export const REPO = 'https://github.com/D1se0/diskspace'
export const REPO_WEB = `${REPO}/tree/main/web`
const useEfecto = typeof window === 'undefined' ? useEffect : useLayoutEffect

/** Marca un elemento la primera vez que se ve. */
export function useVista<T extends Element>(margen = '0px 0px -12% 0px'): RefObject<T | null> {
  const ref = useRef<T>(null)
  useEffect(() => {
    const e = ref.current
    if (!e) return
    const o = new IntersectionObserver((v) => { if (v.some((x) => x.isIntersecting)) { e.classList.add('vista'); o.disconnect() } }, { rootMargin: margen })
    o.observe(e)
    return () => o.disconnect()
  }, [margen])
  return ref
}

/** Un título que se deposita palabra a palabra y se comprime al asentarse. */
export function Titulo({ children, nivel = 2, clase = '', id }: { children: string; nivel?: 1 | 2 | 3; clase?: string; id?: string }) {
  const ref = useVista<HTMLHeadingElement>()
  const T = `h${nivel}` as 'h2'
  return (
    <T ref={ref} id={id} className={`titulo ${clase}`}>
      {children.split(' ').map((p, i) => <span key={i}><span className="palabra" style={{ '--i': i } as CSSProperties}>{p}</span>{' '}</span>)}
    </T>
  )
}
/** Cae desde arriba y se posa: aquí nada sube ni aparece flotando. */
export function Cae({ children, orden = 0, clase = '', como: E = 'div' }: { children: ReactNode; orden?: number; clase?: string; como?: 'div' | 'li' | 'p' | 'figure' }) {
  const ref = useVista<HTMLElement>()
  return <E ref={ref as never} className={`cae ${clase}`} style={{ '--i': orden } as CSSProperties}>{children}</E>
}

/** Una muestra pequeña, pintada con el mismo motor que el testigo. */
export function Muestra({ textura, mineral, w = 44, h = 34, duda = false, clase = '' }: { textura: Textura; mineral: Mineral; w?: number; h?: number; duda?: boolean; clase?: string }) {
  const ref = useRef<HTMLCanvasElement>(null)
  useEffect(() => {
    const c = ref.current
    if (!c) return
    const o = new IntersectionObserver((v) => {
      if (!v.some((x) => x.isIntersecting)) return
      o.disconnect()
      const d = Math.min(2, devicePixelRatio || 1)
      c.width = w * d; c.height = h * d
      const g = c.getContext('2d')!
      g.scale(d, d)
      const ry = (w / 2) * 0.15
      pintarPieza(g, { cx: w / 2, y: ry + 3, w: w - 3, h: h - ry * 2 - 6, giro: 0.4, textura, mineral, tapa: true, duda, semilla: 3 })
      c.style.background = 'none'
    }, { rootMargin: '200px' })
    o.observe(c)
    return () => o.disconnect()
  }, [textura, mineral, w, h, duda])
  return <canvas ref={ref} aria-hidden="true" className={`muestra ${clase}`} style={{ width: w, height: h, background: MINERALES[mineral] }} />
}

/** El límite entre dos estratos. Se agita con la velocidad del desplazamiento. */
function Borde() {
  const ref = useRef<SVGSVGElement>(null)
  useEffect(() => {
    const svg = ref.current
    if (!svg) return
    const v = [...svg.querySelectorAll('path')]
    let visto = false
    let amp = 1
    const s = Math.random() * 9
    const dibujar = (t: number) => {
      const a = amp
      v.forEach((p, k) => {
        let d = ''
        for (let i = 0; i <= 40; i++) {
          const x = i / 40
          const y = 46 + k * 11 + (Math.sin(x * 7 + s + t * 0.9) * 13 + Math.sin(x * 17 + s * 2 - t * 1.4) * 5) * a + Math.sin(x * 43 + s) * 1.6
          d += `${i ? 'L' : 'M'}${(x * 1000).toFixed(0)} ${y.toFixed(1)}`
        }
        p.setAttribute('d', k === 0 ? `${d}L1000 122L0 122Z` : d)
      })
    }
    dibujar(0)
    const o = new IntersectionObserver((e) => { visto = e.some((x) => x.isIntersecting) })
    o.observe(svg)
    const fin = cadaPaso((dt, t) => {
      if (!visto || quieto()) return false
      const meta = 1 + Math.min(1.3, Math.abs(ritmo.vel) / 1800)
      amp += (meta - amp) * Math.min(1, dt * 5)
      if (Math.abs(meta - amp) < 0.004 && !ritmo.vel) return false
      dibujar(t)
      return true
    })
    return () => { o.disconnect(); fin() }
  }, [])
  return (
    <svg ref={ref} className="borde" viewBox="0 0 1000 120" preserveAspectRatio="none" aria-hidden="true">
      <path className="masa" d="M0 46L1000 46L1000 122L0 122Z" /><path className="veta" /><path className="veta dos" />
    </svg>
  )
}

export interface PropsEstrato<Q> { id: string; tono: string; children: ReactNode; pose?: Pose<Q>; q?: Q; alPulsar?: (id: number) => void; clase?: string; fijo?: boolean; sinBorde?: boolean; nombre?: string }
/** Una sección de la página. Con `fijo`, el contenido se queda quieto mientras se perfora. */
export function Estrato<Q>({ id, tono, children, pose, q, alPulsar, clase = '', fijo = false, sinBorde = false, nombre }: PropsEstrato<Q>) {
  const ref = useRef<HTMLElement>(null)
  const reg = useRef<Parameters<typeof testigo.registrar>[0] | null>(null)
  useEfecto(() => {
    const seccion = ref.current!
    const hueco = seccion.querySelector<HTMLElement>('[data-hueco]') ?? seccion
    reg.current = { seccion, hueco, pose: (pose ?? varilla) as Pose<never>, q, ...(alPulsar ? { alPulsar } : {}) }
    return testigo.registrar(reg.current)
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [pose])
  useEffect(() => {
    if (reg.current) { reg.current.q = q; if (alPulsar) reg.current.alPulsar = alPulsar; testigo.avisar() }
  })
  return (
    <section ref={ref} id={id} aria-label={nombre} className={`estrato ${tono} ${fijo ? 'fijo' : ''} ${clase}`}>
      {!sinBorde && <Borde />}
      <div className="escena">{children}</div>
    </section>
  )
}

export function Lienzo() {
  const ref = useRef<HTMLCanvasElement>(null)
  const nota = useRef<HTMLDivElement>(null)
  const [id, setId] = useState<number | null>(null)
  useEfecto(() => testigo.montar(ref.current!), [])
  useEffect(() => {
    testigo.alSenalar = (i, x, y) => {
      setId(i)
      const n = nota.current
      if (n && i !== null) n.style.transform = `translate(${Math.min(innerWidth - 270, x + 18)}px, ${Math.min(innerHeight - 110, y + 16)}px)`
    }
    return () => { testigo.alSenalar = null }
  }, [])
  const c = id === null ? null : CAPAS[id]!
  return (
    <>
      <canvas ref={ref} className="lienzo" aria-hidden="true" />
      <div ref={nota} className={`lamina ${c ? 'se-ve' : ''}`} aria-hidden="true">
        {c && <><b>{c.nombre}</b><span>{tamano(c.gb)} · {edad(c.dias)}</span><span>{NOMBRE_VEREDICTO[c.veredicto]}</span></>}
      </div>
    </>
  )
}

export function Boton({ children, href, alPulsar, clase = '', ...o }: { children: ReactNode; href?: string; alPulsar?: () => void; clase?: string; disabled?: boolean; 'aria-pressed'?: boolean; 'aria-expanded'?: boolean }) {
  const d = <><span className="cara">{children}</span><i aria-hidden="true" /><i aria-hidden="true" /><i aria-hidden="true" /></>
  return href ? <a className={`boton ${clase}`} href={href}>{d}</a> : <button type="button" className={`boton ${clase}`} onClick={alPulsar} {...o}>{d}</button>
}

const PAGINAS = [['manual/', 'Manual'], ['reglas/', 'Reglas'], ['hoja-de-ruta/', 'Hoja de ruta']] as const
export function Cabecera({ actual = '' }: { actual?: string }) {
  return (
    <header className="cabecera">
      <a className="marca" href={BASE} aria-current={actual === '' ? 'page' : undefined}><svg viewBox="260 80 504 868" aria-hidden="true"><path d="M272 150C272 86 752 86 752 150V874C752 958 272 958 272 874Z" fill="#14201E" /><path d="M304 158Q512 238 720 158V330Q512 410 304 330Z" fill="#D9B81C" /><path d="M304 362Q512 442 720 362V600Q512 680 304 600Z" fill="#1E8263" /><path d="M304 632Q512 712 720 632V700Q512 780 304 700Z" fill="#7A5AA6" /><path d="M304 732Q512 812 720 732V866Q512 946 304 866Z" fill="#5A666B" /></svg>Diskspace</a>
      <nav aria-label="Principal">
        {PAGINAS.map(([h, n]) => <a key={h} href={BASE + h} aria-current={actual === h ? 'page' : undefined}>{n}</a>)}
        <a href={REPO}>GitHub</a>
      </nav>
    </header>
  )
}
