import { useEffect, useMemo, useRef, useState, type CSSProperties } from 'react'
import { CAPAS, FAMILIAS, MINERALES, NOMBRE_COSTE, NOMBRE_VEREDICTO, TOTAL, VEREDICTOS, buscarCapa, edad, miles, reunir, suma, tamano, type Veredicto } from '../datos/disco'
import { datos, publicada } from '../datos/indice'
import { MEJORAS } from '../datos/ruta'
import { columna, deVeredicto, ficha, mapa, reunion, superficie, veredictos, type Lectura } from '../motor/escenas'
import { BASE, Boton, Cabecera, Cae, Estrato, Lienzo, Muestra, REPO, Titulo } from '../piezas/base'
import { Consola } from '../piezas/Consola'
import { Pie } from '../piezas/Pie'
import { Sonda } from '../piezas/Sonda'
import { Tamiz } from '../piezas/Tamiz'
import { Millon } from '../piezas/Millon'
import { CorteDeLuz } from '../piezas/CorteDeLuz'
import { Ventana } from '../piezas/Ventana'

function Nombre() {
  const ref = useRef<HTMLHeadingElement>(null)
  useEffect(() => {
    // Las letras ceden bajo el puntero, como un material blando.
    const h = ref.current!
    const letras = [...h.querySelectorAll<HTMLElement>('.letra')]
    if (!matchMedia('(hover: hover) and (prefers-reduced-motion: no-preference)').matches) return
    let pedido = 0
    let x = -999
    const pintar = () => {
      pedido = 0
      for (const l of letras) {
        const b = l.getBoundingClientRect()
        const d = Math.max(0, 1 - Math.abs(x - (b.left + b.width / 2)) / 260)
        l.style.transition = 'transform .5s cubic-bezier(.2,1.25,.35,1)'
        l.style.transformOrigin = '50% 100%'
        l.style.transform = d ? `scaleY(${(1 - d * 0.34).toFixed(3)})` : ''
      }
    }
    const mover = (e: PointerEvent) => { x = e.clientX; pedido ||= requestAnimationFrame(pintar) }
    const salir = () => { x = -999; pedido ||= requestAnimationFrame(pintar) }
    h.addEventListener('pointermove', mover)
    h.addEventListener('pointerleave', salir)
    return () => { h.removeEventListener('pointermove', mover); h.removeEventListener('pointerleave', salir); cancelAnimationFrame(pedido) }
  }, [])
  return (
    <h1 ref={ref} className="nombre">
      <span className="oculto">Diskspace</span>
      <span aria-hidden="true">{['Disk', 'space'].map((g, k) => <span key={g} className="grupo">{[...g].map((l, i) => (l === 'i' ? <span key={i} className="i" data-hueco="">i</span> : <span key={i} className="letra" style={{ '--i': k * 4 + i } as CSSProperties}>{l}</span>))}</span>)}</span>
    </h1>
  )
}

const TEXTO_VEREDICTO: Record<Veredicto, [string, string]> = {
  listo: ['Se puede retirar.', 'Hay una regla comprobada que lo reconoce, se repone solo y no he encontrado nada que lo necesite.'],
  regenerable: ['Vuelve, pero cuesta.', 'Se puede recuperar después con tiempo o con una descarga. La ficha dice con qué orden.'],
  'decide-tu': ['Es tuyo o es único.', 'Fotos, documentos, cosas sin copia conocida. Diskspace no puede saber cuánto valen para ti, y no lo intenta.'],
  'en-uso': ['Algo lo necesita ahora.', 'Un programa lo tiene abierto, un servicio lo menciona o el proyecto está en marcha. No conviene tocarlo.'],
  protegido: ['Diskspace no lo borra nunca.', 'Sistema, claves, perfiles de navegador, correo, historiales de Git. La lista manda sobre cualquier regla y no se puede desactivar.'],
}

function Veredictos() {
  const [elegido, setElegido] = useState<Veredicto>('listo')
  return (
    <Estrato id="veredictos" nombre="Los cinco veredictos" tono="luz" fijo clase="al-reves" pose={veredictos} q={{ elegido }} alPulsar={(id) => setElegido(CAPAS[id]!.veredicto)}>
      <div>
        <Titulo>Cinco respuestas a «¿puedo borrarlo?»</Titulo>
        <div className="selector" role="group" aria-label="Veredictos">
          {VEREDICTOS.map((v) => (
            <button key={v} type="button" aria-pressed={v === elegido} onClick={() => setElegido(v)}>
              <Muestra textura={v} mineral={v === 'listo' ? 'azufre' : v === 'regenerable' ? 'malaquita' : v === 'decide-tu' ? 'amatista' : v === 'en-uso' ? 'azurita' : 'basalto'} />
              <span>{NOMBRE_VEREDICTO[v]}</span><span>{tamano(suma(deVeredicto(v)))}</span>
            </button>
          ))}
        </div>
        <p className="explica cambia" key={elegido} aria-live="polite"><b>{TEXTO_VEREDICTO[elegido][0]}</b>{TEXTO_VEREDICTO[elegido][1]}</p>
      </div>
      <div className="hueco" data-hueco="" />
    </Estrato>
  )
}

const LECTURAS: { id: Lectura; nombre: string; texto: string }[] = [
  { id: 'profundidad', nombre: 'Profundidad: antigüedad', texto: 'Lo reciente está arriba. Cada línea une la misma fecha en las siete columnas, como al comparar sondeos de un terreno.' },
  { id: 'grosor', nombre: 'Grosor: tamaño', texto: 'Una capa el doble de gruesa ocupa el doble. Aquí destacan las que pasan de 25 GB.' },
  { id: 'textura', nombre: 'Textura: veredicto', texto: '' },
  { id: 'color', nombre: 'Color: tipo de contenido', texto: '' },
  { id: 'grieta', nombre: 'Grieta: algo sin comprobar', texto: 'Una grieta en el borde avisa de que hubo algo que Diskspace no pudo comprobar. La ficha dice qué fue.' },
]
const COLORES = ['malaquita', 'azufre', 'amatista', 'azurita', 'cobre', 'turquesa', 'basalto'] as const
function Mapa() {
  const [lectura, setLectura] = useState<Lectura>('profundidad')
  const [pulso, setPulso] = useState(0)
  const [parado, setParado] = useState(false)
  useEffect(() => {
    if (lectura !== 'textura' && lectura !== 'color') return
    if (parado || matchMedia('(prefers-reduced-motion: reduce)').matches) return
    const i = setInterval(() => setPulso((p) => p + 1), 2200)
    return () => clearInterval(i)
  }, [lectura, parado])
  const l = LECTURAS.find((x) => x.id === lectura)!
  const v = VEREDICTOS[pulso % 5]!
  const color = COLORES[pulso % 7]!
  return (
    <Estrato id="mapa" nombre="Cómo leer el mapa" tono="noche" fijo clase="al-reves" pose={mapa} q={{ lectura, pulso }}>
      <div>
        <Titulo>Siete sondeos, un mapa</Titulo>
        <p className="tenue">Es la pantalla principal de la app. Cada columna es una zona de tu disco. Pulsa para ver qué cuenta cada rasgo.</p>
        <div className="fichas" role="group" aria-label="Rasgos del mapa">
          {LECTURAS.map((x) => <button key={x.id} type="button" className="ficha" aria-pressed={x.id === lectura} onClick={() => { setLectura(x.id); setPulso(0) }}>{x.nombre}</button>)}
        </div>
        <div className="explica cambia" key={lectura + pulso}>
          {lectura === 'textura' ? <p><b>{NOMBRE_VEREDICTO[v]}</b>{TEXTO_VEREDICTO[v][0]} Cada veredicto tiene su dibujo, así que se distinguen sin depender del color.</p>
            : lectura === 'color' ? <p><b>{FAMILIAS[color]}</b>El color dice de qué tipo es el contenido, nunca si es peligroso.</p>
              : <p><b>{l.nombre}</b>{l.texto}</p>}
        </div>
        {(lectura === 'textura' || lectura === 'color') && (
          <div className="fichas">
            <button type="button" className="ficha" onClick={() => { setParado(true); setPulso((p) => p + 1) }}>Siguiente</button>
            <button type="button" className="ficha" aria-pressed={parado} onClick={() => setParado(!parado)}>{parado ? 'Seguir solo' : 'Pausar'}</button>
          </div>
        )}
      </div>
      <div className="hueco" data-hueco="" role="img" aria-label="Siete columnas de capas, una por zona del disco: desarrollo, fotos y vídeo, aplicaciones, juegos, sistema, descargas y documentos" />
    </Estrato>
  )
}

const FICHAS: { corto: string; capa: string; r: [string, string][] }[] = [
  { corto: 'Dependencias', capa: 'Dependencias de 14 proyectos de Node', r: [['¿Qué es?', 'Bibliotecas descargadas para que funcionen estos proyectos.'], ['¿Qué pasa si lo borro?', 'Los proyectos no arrancarán hasta que las instales de nuevo.'], ['¿Puedo recuperarlo?', 'Ejecuta «npm install» en cada proyecto; hace falta conexión.'], ['¿Cuánto espacio gano?', 'Unos 24,6 GB, cuando se vacíe la papelera.'], ['¿Quién lo creó y quién lo usa?', 'Las instala Node según la lista de cada proyecto.']] },
  { corto: 'Caché', capa: 'Caché de navegadores', r: [['¿Qué es?', 'Copias temporales que el navegador guarda para ir más rápido.'], ['¿Qué pasa si lo borro?', 'Irá algo más lento la primera vez y volverá a crearlas.'], ['¿Puedo recuperarlo?', 'Se crea sola al navegar.'], ['¿Cuánto espacio gano?', 'Unos 2,6 GB, cuando se vacíe la papelera.'], ['¿Quién lo creó y quién lo usa?', 'La crea y la usa el navegador.']] },
  { corto: 'Fotos', capa: 'Biblioteca de fotos', r: [['¿Qué es?', 'El interior de tu biblioteca de fotos.'], ['¿Qué pasa si lo borro?', 'Perderías fotos que quizá no están en otro sitio.'], ['¿Puedo recuperarlo?', 'Solo desde una copia de seguridad.'], ['¿Cuánto espacio gano?', 'Nada: no se puede retirar desde Diskspace.'], ['¿Quién lo creó y quién lo usa?', 'Las hiciste tú, y las gestiona tu programa de fotos.']] },
  { corto: 'Modelos de IA', capa: 'Modelos de Ollama', r: [['¿Qué es?', 'Modelos de IA descargados. Suelen ocupar varios GB cada uno.'], ['¿Qué pasa si lo borro?', 'Habrá que descargarlos otra vez. Los que hayas creado tú se perderían.'], ['¿Puedo recuperarlo?', 'Sí, con Ollama, si siguen publicados.'], ['¿Cuánto espacio gano?', 'Unos 18,3 GB, cuando se vacíe la papelera.'], ['¿Quién lo creó y quién lo usa?', 'Los descarga Ollama cuando se los pides.']] },
]
function Ficha() {
  const [i, setI] = useState(0)
  const f = FICHAS[i]!
  const c = buscarCapa(f.capa)
  return (
    <Estrato id="ficha" nombre="La ficha de una capa" tono="agua" fijo pose={ficha} q={{ capa: c.id }} alPulsar={(id) => { const n = FICHAS.findIndex((x) => buscarCapa(x.capa).id === id); if (n >= 0) setI(n) }}>
      <div>
        <Titulo>Abre una capa y pregúntale</Titulo>
        <div className="fichas" role="group" aria-label="Capas de ejemplo">
          {FICHAS.map((x, k) => <button key={x.capa} type="button" className="ficha" aria-pressed={k === i} onClick={() => setI(k)}>{x.corto}</button>)}
        </div>
        <p><b>{c.nombre}</b><br />{NOMBRE_VEREDICTO[c.veredicto]} · {tamano(c.gb)} · {edad(c.dias)}</p>
        <dl className="preguntas" key={i} style={{ marginTop: 14 }}>
          {f.r.map(([p, r], k) => <div key={p} style={{ '--i': k } as CSSProperties}><dt>{p}</dt><dd>{r}</dd></div>)}
        </dl>
      </div>
      <div className="hueco" data-hueco="" />
    </Estrato>
  )
}

function Reunir() {
  const [meta, setMeta] = useState(20)
  const [estado, setEstado] = useState<'propuesta' | 'movido'>('propuesta')
  const van = useMemo(() => reunir(meta), [meta])
  const total = suma(van)
  const llega = total >= meta
  return (
    <Estrato id="reunir" nombre="Reunir espacio" tono="luz" fijo pose={reunion} q={{ elegidas: van.map((c) => c.id), meta, estado }}>
      <div>
        <Titulo>{`«Necesito ${meta} GB»`}</Titulo>
        <p>Mueve la cantidad. Es el mismo algoritmo de la app: primero lo que está listo y después lo que menos cueste recuperar. Lo personal no entra.</p>
        <label className="oculto" htmlFor="meta">Cantidad que necesitas, en GB</label>
        <input id="meta" type="range" min={1} max={200} value={meta} disabled={estado === 'movido'} onChange={(e) => setMeta(Number(e.target.value))} aria-valuetext={`${meta} GB`} />
        <p aria-live="polite">{estado === 'movido' ? <b>Movido a la papelera: {tamano(total)}. Se liberará al vaciarla.</b> : llega ? <><b>Reúno {tamano(total)}</b> con {van.length} {van.length === 1 ? 'capa' : 'capas'}.</> : <><b>Sin tocar nada tuyo solo llego a {tamano(total)}.</b> El resto lo decides tú.</>}</p>
        <ul className="lista-corta" tabIndex={0} aria-label="Lo que se retiraría">
          {van.map((c) => <li key={c.id}><Muestra textura={c.veredicto} mineral={c.mineral} w={36} h={28} /><span>{c.nombre}<small>{NOMBRE_VEREDICTO[c.veredicto]} · {NOMBRE_COSTE[c.coste]}</small></span><b>{tamano(c.gb)}</b></li>)}
        </ul>
        <div className="botones">
          {estado === 'propuesta' ? <Boton alPulsar={() => setEstado('movido')}>Mover a la papelera</Boton> : <Boton alPulsar={() => setEstado('propuesta')}>Deshacer</Boton>}
        </div>
      </div>
      <div className="hueco" data-hueco="" />
    </Estrato>
  )
}

export function Portada() {
  const destacadas = MEJORAS.filter((m) => m.destacada)
  return (
    <>
      <Lienzo />
      <Cabecera />
      <main id="contenido">
        <Estrato id="inicio" nombre="Diskspace" tono="luz" sinBorde clase="portada" pose={superficie}>
          <Nombre />
          <div className="pie">
            <div>
              <p className="lema">Tu disco se ha ido llenando por capas. Diskspace las corta, te dice qué es cada una y cuál puedes retirar.</p>
              <div className="botones">{publicada ? <Boton href={`${BASE}manual/#instalar`}>Descargar</Boton> : <Boton href="#columna">Empezar a perforar</Boton>}<a href={publicada ? '#columna' : `${BASE}manual/`}>{publicada ? 'Empezar a perforar' : 'Leer el manual'}</a></div>
            </div>
          </div>
          <p className="baja" aria-hidden="true">Cuanto más bajes, más antiguo</p>
        </Estrato>

        <Estrato id="columna" nombre="Un disco entero" tono="luz" fijo sinBorde pose={columna}>
          <div>
            <Titulo>{`${Math.round(TOTAL)} GB en una sola columna`}</Titulo>
            <p className="entrada">Este es un disco de ejemplo, el mismo que trae la app. Arriba, lo de hoy. Abajo, lo que nadie ha tocado en años.</p>
            <dl className="datos">
              <div><dt>Archivos</dt><dd>{miles(CAPAS.reduce((n, c) => n + c.archivos, 0))}</dd></div>
              <div><dt>Capas que significan algo</dt><dd>{CAPAS.length}</dd></div>
              <div><dt>Listo para retirar</dt><dd>{tamano(suma(deVeredicto('listo')))}</dd></div>
              <div><dt>Solo puedes decidirlo tú</dt><dd>{tamano(suma(deVeredicto('decide-tu')))}</dd></div>
            </dl>
            <p className="tenue" style={{ marginTop: 22 }}>Señala o toca una capa para leerla. Con el ratón, muévelo de lado para hacer girar el testigo.</p>
          </div>
          <div className="hueco" data-hueco="" role="img" aria-label="Un testigo cilíndrico con las cuarenta capas del disco, ordenadas de la más reciente a la más antigua" />
        </Estrato>

        <Veredictos />
        <Mapa />
        <Ficha />

        <Estrato id="tamiz" nombre="Las comprobaciones" tono="azufre">
          <div className="fino">
            <Titulo>Nada pasa sin cribarse</Titulo>
            <p className="entrada">Una regla propone un veredicto y nueve comprobaciones lo ponen a prueba. Solo pueden empeorarlo. Suelta una muestra y mira dónde se queda.</p>
            <Tamiz />
          </div>
        </Estrato>

        <Reunir />

        <Estrato id="luz" nombre="Qué pasa si se va la luz" tono="cinabrio">
          <div className="fino">
            <Titulo>Corta la luz a mitad</Titulo>
            <p className="entrada">Diskspace anota cada paso antes de darlo. Si se cierra de golpe, al abrir compara lo anotado con lo que hay en el disco. Pruébalo.</p>
            <CorteDeLuz />
          </div>
        </Estrato>

        <Estrato id="terminal" nombre="La terminal" tono="noche">
          <div className="fino">
            <Titulo>Todo, también desde la terminal</Titulo>
            <p className="entrada">Son salidas reales, grabadas en una carpeta inventada. Elige una orden o escríbela.</p>
            <Consola />
            <div className="botones"><Boton href={`${BASE}manual/#terminal`}>Las 15 órdenes, una a una</Boton></div>
          </div>
        </Estrato>

        <Estrato id="app" nombre="La app" tono="azur">
          <div className="fino">
            <Titulo>No es un vídeo, es la app</Titulo>
            <p className="entrada">La interfaz real de Diskspace, funcionando aquí con el disco de ejemplo. Ábrela y toca lo que quieras: no lee nada de tu equipo.</p>
            <Ventana />
          </div>
        </Estrato>

        <Estrato id="millon" nombre="Velocidad" tono="verde">
          <div className="fino"><Millon /></div>
        </Estrato>

        <Estrato id="futuro" nombre="Lo que viene" tono="luz">
          <div className="fino">
            <Titulo>Capas que aún no se han posado</Titulo>
            <p className="entrada">La versión {datos.version} está terminada{!publicada && ' y sin publicar'}. Esto es lo que cae después. Sin fechas, porque no las hay.</p>
            <div className="cielo">
              {destacadas.map((m, i) => (
                <Cae key={m.titulo} orden={i} clase={`losa ${m.mineral === 'azufre' ? 'clara' : ''}`}>
                  <h3>{m.titulo}</h3><p>{m.texto}</p>
                  <style>{`.cielo > :nth-child(${i + 1}){--color:${m.mineral === 'cobre' || m.mineral === 'turquesa' ? '#1d6d72' : MINERALES[m.mineral]};--col:${[5, 4, 3, 4, 3, 5][i % 6]};--alto:${[210, 260, 190, 230, 280, 200][i % 6]}px}`}</style>
                </Cae>
              ))}
            </div>
            <div className="botones"><Boton href={`${BASE}hoja-de-ruta/`}>Ver la hoja de ruta</Boton><a href={REPO}>Seguir el código en GitHub</a></div>
          </div>
        </Estrato>
      </main>
      <Pie />
      <Sonda secciones={[['inicio', 'Superficie', 'luz'], ['columna', 'Un disco entero', 'luz'], ['veredictos', 'Los cinco veredictos', 'luz'], ['mapa', 'El mapa', 'noche'], ['ficha', 'La ficha', 'agua'], ['tamiz', 'Las comprobaciones', 'azufre'], ['reunir', 'Reunir espacio', 'luz'], ['luz', 'Si se va la luz', 'cinabrio'], ['terminal', 'La terminal', 'noche'], ['app', 'La app', 'azur'], ['millon', 'Velocidad', 'verde'], ['futuro', 'Lo que viene', 'luz'], ['fondo', 'La roca', 'basalto']]} edades />
    </>
  )
}
