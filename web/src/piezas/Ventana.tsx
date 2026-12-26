import { useRef, useState, type CSSProperties } from 'react'
import { BASE, Boton } from './base'

const SECCIONES: [string, string, string][] = [
  ['disco', 'Disco', 'El mapa de capas y la lista. Desde aquí se abre cada ficha y se llena la bandeja.'],
  ['objetivo', 'Reunir espacio', 'Dices cuánto necesitas y propone la combinación con menos riesgo.'],
  ['buscar', 'Buscar', 'Por nombre y con filtros de tipo, tamaño, antigüedad, veredicto y carpeta.'],
  ['copias', 'Duplicados', 'Archivos con el mismo contenido, comparados byte a byte. Siempre queda una copia.'],
  ['proyectos', 'Proyectos', 'Qué puede volver a crear cada proyecto y si su trabajo está a salvo en Git.'],
  ['crecido', 'Qué ha crecido', 'La diferencia con un análisis anterior, de mayor a menor.'],
  ['historial', 'Historial', 'Todo lo retirado, por qué, y si todavía puede volver.'],
  ['ignorados', 'Ignorados', 'Lo que pediste no volver a sugerir.'],
  ['informe', 'Informe', 'Una página para leer, una hoja de cálculo o datos para otro programa.'],
]
export function Ventana() {
  const [i, setI] = useState(0)
  const [previa, setPrevia] = useState(0)
  const [viva, setViva] = useState(false)
  const marco = useRef<HTMLIFrameElement>(null)
  const ir = (k: number) => {
    setPrevia(i)
    setI(k)
    marco.current?.contentDocument?.querySelector<HTMLElement>(`[data-seccion=${SECCIONES[k]![0]}]`)?.click()
  }
  const [id, nombre, texto] = SECCIONES[i]!
  const foto = (k: number) => `${BASE}capturas/${SECCIONES[k]![0]}.webp`
  return (
    <>
      <div className="fichas" role="group" aria-label="Secciones de la app" style={{ marginTop: 30 }}>
        {SECCIONES.map((s, k) => <button key={s[0]} type="button" className="ficha" aria-pressed={k === i} onClick={() => ir(k)}>{s[1]}</button>)}
      </div>
      <p className="cambia" key={id} aria-live="polite"><b>{nombre}.</b> {texto}</p>
      <div className="ventana">
        <div className="marco">
          {viva ? <iframe ref={marco} src={`${BASE}app/index.html?datos=normal`} title="Diskspace con datos de ejemplo" onLoad={() => { if (i) setTimeout(() => ir(i), 900) }} /> : (
            <>
              <img src={foto(previa)} alt="" width={1440} height={900} loading="lazy" />
              <div key={id}>{Array.from({ length: 8 }, (_, k) => <div key={k} className="tira" style={{ '--i': k, '--s': k % 2 ? 1 : -1, top: `${k * 12.5}%` } as CSSProperties}><img src={foto(i)} alt={k ? '' : `Pantalla «${nombre}» de Diskspace`} width={1440} height={900} loading="lazy" /></div>)}</div>
            </>
          )}
        </div>
      </div>
      <div className="botones">
        <Boton alPulsar={() => setViva(!viva)}>{viva ? 'Cerrar la app' : 'Usar la app aquí'}</Boton>
        <a href={`${BASE}app/index.html?datos=normal`}>Abrirla a pantalla completa</a>
      </div>
    </>
  )
}
