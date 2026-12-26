import type { CSSProperties, ReactNode } from 'react'
import { MINERALES } from '../datos/disco'
import { datos } from '../datos/indice'
import { ETAPAS, FASES, MEJORAS, type Etapa } from '../datos/ruta'
import { Cabecera, Cae, Estrato, Lienzo, REPO, Titulo, useVista } from '../piezas/base'
import { Pie } from '../piezas/Pie'

/** Negritas, código y enlaces de los documentos del repositorio. */
function Marcado({ texto }: { texto: string }) {
  const partes: ReactNode[] = []
  let k = 0
  let resto = texto
  const r = /\*\*(.+?)\*\*|`(.+?)`|\[(.+?)\]\((.+?)\)/
  for (let m = r.exec(resto); m; m = r.exec(resto)) {
    partes.push(resto.slice(0, m.index))
    if (m[1]) partes.push(<b key={k++}>{m[1]}</b>)
    else if (m[2]) partes.push(<code key={k++}>{m[2]}</code>)
    else partes.push(<a key={k++} href={/^https?:/.test(m[4]!) ? m[4] : `${REPO}/blob/main/docs/${m[4]}`}>{m[3]}</a>)
    resto = resto.slice(m.index + m[0].length)
  }
  return <>{partes}{resto}</>
}
function Hecha({ f }: { f: (typeof FASES)[number] }) {
  const ref = useVista<HTMLLIElement>()
  return <li ref={ref} className="hecha" style={{ '--c': MINERALES[f.mineral], '--alto': `${f.alto}px` } as CSSProperties}><div className="bloque-roca" aria-hidden="true" /><div><h3>{f.nombre}</h3><p>{f.texto}</p></div></li>
}

export function HojaDeRuta() {
  const { cambios, versiones } = datos.actividad
  return (
    <>
      <Lienzo />
      <div className="pagina luz">
        <Cabecera actual="hoja-de-ruta/" />
        <main id="contenido">
          <div className="ruta-cielo">
            <Titulo nivel={1} clase="gran">Lo que está por caer</Titulo>
            <p className="entrada">Arriba flotan las mejoras pendientes. Abajo, ya convertido en roca, lo que está hecho. El orden es una propuesta y no hay fechas prometidas.</p>
            {(Object.keys(ETAPAS) as Etapa[]).map((e) => (
              <section key={e} className={`etapa ${e}`} aria-labelledby={`et-${e}`}>
                <Titulo id={`et-${e}`}>{ETAPAS[e].nombre}</Titulo>
                <p>{ETAPAS[e].texto}</p>
                <ul className="flotan">
                  {MEJORAS.filter((m) => m.etapa === e).map((m, i) => <Cae como="li" key={m.titulo} orden={i}><div className="flota" style={{ '--c': MINERALES[m.mineral], '--n': i % 3 } as CSSProperties}><h3>{m.titulo}</h3><p>{m.texto}</p></div></Cae>)}
                </ul>
              </section>
            ))}
          </div>
          <Estrato id="hecho" nombre="Lo que ya está hecho" tono="agua">
            <div className="fino">
              <Titulo>Lo que ya es roca</Titulo>
              <p className="entrada">Las ocho fases de la versión {datos.version}. La más antigua, al fondo.</p>
              <ol className="columna-hecha" reversed>{FASES.map((f) => <Hecha key={f.nombre} f={f} />)}</ol>
            </div>
          </Estrato>
          <Estrato id="cambios" nombre="Cambios" tono="noche">
            <div className="fino">
              <Titulo>Versión a versión</Titulo>
              <p className="entrada">Sale del registro de cambios del repositorio y se actualiza sola.</p>
              {datos.cambios.map((c) => (
                <section key={c.titulo} className="version"><h3 className="lema">{c.titulo}{!versiones.some((v) => v.nombre.replace(/^v/, '') === c.titulo) && ' · sin publicar'}</h3><ul className="puntos">{c.puntos.map((p) => <li key={p}><Marcado texto={p} /></li>)}</ul></section>
              ))}
              {cambios.length > 0 && <section className="version"><h3 className="lema">Últimos cambios en el código</h3><ul className="puntos">{cambios.map((c) => <li key={c.huella}><a href={`${REPO}/commit/${c.huella}`}><code>{c.huella.slice(0, 7)}</code></a> {c.texto} <span className="tenue">{c.fecha}</span></li>)}</ul></section>}
            </div>
          </Estrato>
          <Estrato id="pendiente" nombre="Sin verificar" tono="luz">
            <div className="fino" style={{ maxWidth: '62rem' }}>
              <Titulo>Lo que no se ha podido comprobar</Titulo>
              <p className="entrada">La lista completa, tal como está en el repositorio. Si algo no se ha ejecutado, aquí lo pone.</p>
              <div style={{ marginTop: 34 }}>
                {datos.pendiente.map((s) => <details key={s.titulo}><summary>{s.titulo} <span className="tenue">({s.puntos.length})</span></summary><ul className="puntos">{s.puntos.map((p) => <li key={p}><Marcado texto={p} /></li>)}</ul></details>)}
              </div>
            </div>
          </Estrato>
        </main>
      </div>
      <Pie />
    </>
  )
}
export function Perdido() {
  return (
    <>
      <Lienzo />
      <div className="pagina luz"><Cabecera actual="404" /><main id="contenido" className="catalogo" style={{ minHeight: '80vh' }}><Titulo nivel={1} clase="gran">Aquí no hay nada enterrado</Titulo><p className="entrada">Esta página no existe. Prueba con el <a href={`${import.meta.env.BASE_URL}manual/`}>manual</a> o vuelve a la <a href={import.meta.env.BASE_URL}>superficie</a>.</p></main></div>
      <Pie />
    </>
  )
}
