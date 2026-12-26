import { useEffect, useRef, useState } from 'react'
import { Boton, Muestra } from './base'

/**
 * Las mismas fases que `diskspace-clean`: comprobar, anotar, mover y anotar que está hecho.
 * `fase` cuenta cuántas se han completado.
 */
const FASES = [
  'Plan 1: caché de npm, 3,1 GB. Guardo su identidad y la huella de todo su contenido.',
  'Lo compruebo otra vez, justo antes de tocarlo.',
  'Anoto en el historial: «voy a moverlo a la papelera».',
  'Lo muevo.',
  'Anoto: «está en la papelera».',
]
type Estado = 'reposo' | 'trabajando' | 'apagado' | 'reabierto' | 'hecho' | 'omitido'

export function CorteDeLuz() {
  const [fase, setFase] = useState(0)
  const [estado, setEstado] = useState<Estado>('reposo')
  const [cambio, setCambio] = useState(false)
  const [diario, setDiario] = useState<string[]>([])
  const via = useRef<HTMLDivElement>(null)
  const lista = useRef<HTMLUListElement>(null)
  useEffect(() => {
    const medir = () => via.current?.style.setProperty('--viaje', String(via.current.clientWidth * 0.54))
    medir()
    addEventListener('resize', medir)
    return () => removeEventListener('resize', medir)
  }, [])
  useEffect(() => { lista.current?.scrollTo({ top: 1e5 }) }, [diario])
  useEffect(() => {
    if (estado !== 'trabajando') return
    const t = setTimeout(() => {
      if (fase === 1 && cambio) {
        setDiario((d) => [...d, FASES[1]!, 'Ha cambiado desde que lo revisaste. No lo toco.'])
        setEstado('omitido')
        return
      }
      setDiario((d) => [...d, FASES[fase]!])
      setFase(fase + 1)
      if (fase + 1 === FASES.length) setEstado('hecho')
    }, fase === 3 ? 700 : 1150)
    return () => clearTimeout(t)
  }, [estado, fase, cambio])
  const empezar = () => { setFase(0); setDiario([]); setEstado('trabajando') }
  const reabrir = () => {
    const movido = fase >= 4
    setEstado('reabierto')
    setDiario((d) => [...d, '— se ha ido la luz —', 'Diskspace se abre y lee su historial.',
      fase < 3 ? 'No hay nada anotado a medias.' : 'Hay un paso anotado y sin cerrar. Miro el disco.',
      movido ? 'Está en la papelera: el movimiento sí terminó. Lo anoto y se puede restaurar.' : 'Sigue en su sitio: no llegó a moverse. Queda como «sin tocar».'])
  }
  const lejos = fase >= 4 && estado !== 'reposo'
  return (
    <>
      <div className="taller">
        <div ref={via} className={`via ${estado === 'apagado' ? 'apagada' : ''}`}>
          <div className="sitio a">Su sitio</div><div className="sitio b">Papelera</div>
          <div className={`carga ${lejos ? 'lejos' : estado === 'trabajando' && fase === 3 ? 'alza' : ''}`}><Muestra textura="listo" mineral="azufre" w={112} h={72} /></div>
          {estado === 'apagado' && <p className="aviso">Se ha ido la luz.<br />¿Dónde está el archivo?</p>}
          {estado === 'omitido' && <p className="aviso">Se queda donde estaba</p>}
        </div>
        <ul ref={lista} className="diario" aria-live="polite" aria-label="Historial de la operación" tabIndex={0}>
          {diario.length === 0 ? <li>Todavía no ha pasado nada.</li> : diario.map((l, i) => <li key={i}>{l}</li>)}
        </ul>
      </div>
      <div className="botones">
        {estado === 'trabajando' ? <Boton alPulsar={() => setEstado('apagado')}>Cortar la luz ahora</Boton>
          : estado === 'apagado' ? <Boton alPulsar={reabrir}>Volver a encender</Boton>
            : <Boton alPulsar={empezar}>{estado === 'reposo' ? 'Mover a la papelera' : 'Repetir'}</Boton>}
        <button type="button" className="ficha" aria-pressed={cambio} disabled={estado === 'trabajando' || estado === 'apagado'} onClick={() => setCambio(!cambio)}>Que otro programa lo cambie mientras tanto</button>
      </div>
      <p className="tenue" style={{ marginTop: 28 }}>Es una simulación de lo que hace el motor. Los cierres forzados sí están probados de verdad en Linux y Windows; un corte de luz físico, todavía no.</p>
    </>
  )
}
