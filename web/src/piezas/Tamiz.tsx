import { useEffect, useState } from 'react'
import { NOMBRE_VEREDICTO, type Veredicto } from '../datos/disco'
import { CANDIDATOS, PRUEBAS, minimo, peor, type Estado } from '../datos/evidencias'
import { Muestra } from './base'

const DICE: Record<Exclude<Estado, null>, string> = { favor: 'a favor', contra: 'en contra', duda: 'no comprobable' }

export function Tamiz() {
  const [i, setI] = useState(0)
  const [paso, setPaso] = useState(PRUEBAS.length)
  const c = CANDIDATOS[i]!
  const fin = c.resultados.proteccion === 'contra' ? 1 : PRUEBAS.length
  useEffect(() => {
    if (paso >= fin) return
    const t = setTimeout(() => setPaso((p) => p + 1), c.resultados[PRUEBAS[paso]!.id] ? 620 : 210)
    return () => clearTimeout(t)
  }, [paso, fin, c])
  const soltar = (k: number) => { setI(k); setPaso(matchMedia('(prefers-reduced-motion: reduce)').matches ? PRUEBAS.length : 0) }
  const hechas = Math.min(paso, fin)
  let v: Veredicto = c.regla ?? 'decide-tu'
  for (const p of PRUEBAS.slice(0, hechas)) v = peor(v, minimo(p.id, c.resultados[p.id] ?? null))
  const listo = hechas >= fin
  return (
    <div className="tamiz">
      <div>
        <div className="selector" role="group" aria-label="Muestras que puedes cribar" style={{ marginTop: 0 }}>
          {CANDIDATOS.map((x, k) => (
            <button key={x.nombre} type="button" aria-pressed={k === i} onClick={() => soltar(k)}>
              <Muestra textura={x.regla ?? 'sedimento'} mineral={x.mineral} /><span>{x.nombre}</span><span aria-hidden="true">↓</span>
            </button>
          ))}
        </div>
        <div className="fallo-tamiz" aria-live="polite">
          <Muestra key={v} textura={v} mineral={c.mineral} w={78} h={64} clase="cambia" />
          <div><b>{listo ? NOMBRE_VEREDICTO[v] : 'Cribando…'}</b><p>{listo ? c.final : `Por ahora: ${NOMBRE_VEREDICTO[v]}`}</p></div>
        </div>
      </div>
      <ol className="cribas" aria-label={`Comprobaciones de ${c.nombre}`}>
        <li aria-hidden="true" className="cae-muestra" style={{ transform: `translateY(calc(var(--paso) * ${hechas === 0 ? -0.7 : hechas - 1}))` }}><Muestra textura={v} mineral={c.mineral} w={66} h={52} /></li>
        {PRUEBAS.map((p, k) => {
          const e = c.resultados[p.id] ?? null
          const pasada = k < hechas
          return (
            <li key={p.id} className={`criba ${pasada ? 'pasada' : ''} ${pasada && e && e !== 'favor' ? e : ''}`}>
              <span /><span className="que"><b>{p.nombre}</b><br />{pasada && e ? p[e] : fin === 1 && listo && k > 0 ? 'No llega hasta aquí' : 'No hace falta en este caso'.repeat(pasada && !e ? 1 : 0) || '\u00a0'}</span>
              <span className="estado">{pasada && e ? DICE[e] : ''}</span>
            </li>
          )
        })}
      </ol>
    </div>
  )
}
