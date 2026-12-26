import { useEffect, useRef, useState, type FormEvent, type KeyboardEvent } from 'react'
import { datos } from '../datos/indice'

const CORTAS = ['capas --maximo 4', 'explain p/api/node_modules', 'plan --free 1GB', 'buscar tamaño:>100MB --maximo 5', 'duplicados', 'apply 1 --confirmar', 'restaurar 1', 'explain .ssh']
const plegar = (s: string) => s.replace(/["'“”]/g, '').replace(/^diskspace\s+/, '').replace(/\s+/g, ' ').trim()
const CLASES: [RegExp, string][] = [[/Listo para retirar/, 'v-listo'], [/Regenerable con coste/, 'v-regenerable'], [/Decide tú/, 'v-decide-tu'], [/Protegido/, 'v-protegido']]

export function Consola() {
  const [lineas, setLineas] = useState<{ t: string; c: string; n: number }[]>([])
  const [texto, setTexto] = useState('')
  const [antes, setAntes] = useState<string[]>([])
  const [pos, setPos] = useState(-1)
  const [cola, setCola] = useState<{ t: string; c: string }[]>([])
  const ref = useRef<HTMLDivElement>(null)
  const n = useRef(0)
  const visto = useRef(false)

  const ejecutar = (o: string) => {
    const p = plegar(o)
    if (!p) return
    setAntes((a) => [p, ...a.filter((x) => x !== p)].slice(0, 20))
    setPos(-1)
    if (p === 'clear') { setLineas([]); setCola([]); return }
    const g = datos.terminal.find((x) => plegar(x.orden) === p)
    const salida = g ? g.salida || '(sin salida: ha ido bien)' : p === 'help' || p === '--help'
      ? `Grabadas aquí:\n${datos.terminal.map((x) => `  ${plegar(x.orden)}`).join('\n')}`
      : `Esa orden no está grabada en esta página. Escribe «help» para ver las que sí.`
    setCola([{ t: `$ diskspace ${p}`, c: 'orden' }, ...salida.split('\n').map((t) => ({ t, c: CLASES.find(([r]) => r.test(t))?.[1] ?? '' })), ...(g ? [{ t: `código de salida: ${g.codigo}`, c: 'v-protegido' }] : []), { t: '', c: '' }])
  }
  useEffect(() => {
    if (!cola.length) return
    const calma = matchMedia('(prefers-reduced-motion: reduce)').matches
    const cuantas = calma ? cola.length : Math.max(1, Math.ceil(cola.length / 26))
    const t = setTimeout(() => {
      setLineas((l) => [...l, ...cola.slice(0, cuantas).map((x) => ({ ...x, n: n.current++ }))].slice(-300))
      setCola((c) => c.slice(cuantas))
    }, calma ? 0 : 38)
    return () => clearTimeout(t)
  }, [cola])
  useEffect(() => { ref.current?.scrollTo({ top: 1e6 }) }, [lineas])
  useEffect(() => {
    const o = new IntersectionObserver((e) => { if (e.some((x) => x.isIntersecting) && !visto.current) { visto.current = true; ejecutar(CORTAS[0]!) } }, { threshold: 0.3 })
    o.observe(ref.current!)
    return () => o.disconnect()
  }, [])
  const enviar = (e: FormEvent) => { e.preventDefault(); ejecutar(texto); setTexto('') }
  const flechas = (e: KeyboardEvent) => {
    const d = e.key === 'ArrowUp' ? 1 : e.key === 'ArrowDown' ? -1 : 0
    if (!d || !antes.length) return
    e.preventDefault()
    const k = Math.max(-1, Math.min(antes.length - 1, pos + d))
    setPos(k)
    setTexto(k < 0 ? '' : antes[k]!)
  }
  return (
    <>
      <div className="fichas" role="group" aria-label="Órdenes de ejemplo" style={{ marginTop: 30 }}>
        {CORTAS.map((c) => <button key={c} type="button" className="ficha mono" onClick={() => ejecutar(c)}>{c}</button>)}
      </div>
      <div className="consola" style={{ marginTop: 0 }}>
        <div ref={ref} className="salida" role="log" aria-label="Salida de la terminal" tabIndex={0}>
          {lineas.map((l) => <div key={l.n} className={l.c}>{l.t || '\u00a0'}</div>)}
        </div>
        <form onSubmit={enviar}><label htmlFor="orden">$ diskspace</label><input id="orden" value={texto} onChange={(e) => setTexto(e.target.value)} onKeyDown={flechas} placeholder="help" autoComplete="off" autoCapitalize="off" spellCheck={false} /></form>
      </div>
    </>
  )
}
