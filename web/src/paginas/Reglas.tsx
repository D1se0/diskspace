import { useState } from 'react'
import { NOMBRE_VEREDICTO, VEREDICTOS, type Mineral, type Veredicto } from '../datos/disco'
import { datos, type Regla } from '../datos/indice'
import { Cabecera, Lienzo, Muestra, REPO, Titulo } from '../piezas/base'
import { Pie } from '../piezas/Pie'

const MINERAL: Record<string, Mineral> = {
  sistema: 'basalto', papelera: 'basalto', aplicaciones: 'azurita', 'datos-apps': 'azurita', juegos: 'azurita',
  'dependencias-desarrollo': 'malaquita', 'artefactos-compilacion': 'malaquita', contenedores: 'malaquita', 'modelos-ia': 'malaquita', 'bases-datos': 'malaquita',
  caches: 'azufre', temporales: 'azufre', registros: 'azufre', 'actualizaciones-antiguas': 'azufre', fotos: 'amatista', video: 'amatista', audio: 'amatista',
  descargas: 'cobre', comprimidos: 'cobre', 'copias-seguridad': 'cobre', 'maquinas-virtuales': 'cobre', documentos: 'turquesa', correo: 'turquesa', nube: 'turquesa',
}
const CATEGORIA: Record<string, string> = {
  sistema: 'Sistema operativo', aplicaciones: 'Aplicaciones', 'datos-apps': 'Datos de aplicaciones', juegos: 'Juegos', caches: 'Cachés', temporales: 'Temporales', registros: 'Registros y volcados', 'actualizaciones-antiguas': 'Actualizaciones antiguas', papelera: 'Papelera',
  descargas: 'Descargas e instaladores', documentos: 'Documentos', fotos: 'Fotos', video: 'Vídeo', audio: 'Audio', comprimidos: 'Archivos comprimidos', 'copias-seguridad': 'Copias de seguridad', 'maquinas-virtuales': 'Máquinas virtuales', contenedores: 'Contenedores',
  'dependencias-desarrollo': 'Dependencias de desarrollo', 'artefactos-compilacion': 'Compilaciones', 'modelos-ia': 'Modelos de IA', 'bases-datos': 'Bases de datos', correo: 'Correo', nube: 'Nube',
}
const SO: Record<string, string> = { linux: 'Linux', macos: 'macOS', windows: 'Windows', all: 'Todos' }
const plegar = (s: string) => s.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase()

function Una({ r }: { r: Regla }) {
  const [abierta, setAbierta] = useState(false)
  const f = r.frenos
  const frenos = [f.open_handles && 'un programa la tiene abierta', f.active_days && `el proyecto ha cambiado en los últimos ${f.active_days} días`, f.modified_within_minutes && `ha cambiado en los últimos ${f.modified_within_minutes} minutos`, f.lockfiles && 'no hay una lista exacta de versiones para rehacerla'].filter(Boolean)
  return (
    <li className="regla">
      <button type="button" aria-expanded={abierta} onClick={() => setAbierta(!abierta)}>
        <Muestra textura={r.veredicto} mineral={MINERAL[r.categoria] ?? 'basalto'} w={64} h={50} />
        <span>{r.nombre}<small>{NOMBRE_VEREDICTO[r.veredicto]}{!r.verificada && ' · sin confirmar'}</small></span>
      </button>
      {abierta && (
        <dl className="detalle">
          <dt>Qué es</dt><dd>{r.que}</dd>
          <dt>Qué pasa si se borra</dt><dd>{r.siBorro}</dd>
          <dt>Cómo se recupera</dt><dd>{r.recuperar}</dd>
          <dt>Cómo se reconoce</dt>
          {r.rutas.map((x) => <dd key={x.s + x.ruta}>{SO[x.s] ?? x.s}: <code>{x.ruta}</code></dd>)}
          {r.carpeta && <dd>Una carpeta llamada <code>{r.carpeta}</code>{r.vecinos.length > 0 && <>, junto a {r.vecinos.map((v, i) => <span key={v}>{i > 0 && ' o '}<code>{v}</code></span>)}</>}</dd>}
          {r.dentro.length > 0 && <dd>Tiene que contener {r.dentro.map((v, i) => <span key={v}>{i > 0 && ' y '}<code>{v}</code></span>)}</dd>}
          {r.extensiones.length > 0 && <dd>Archivos {r.extensiones.map((v) => `.${v}`).join(', ')}</dd>}
          {frenos.length > 0 && <><dt>Qué la frena</dt><dd>Se vuelve más prudente si {frenos.join(', o si ')}.</dd></>}
          {r.orden && <><dt>Orden oficial</dt><dd><code>{r.orden}</code></dd></>}
          {r.fuente && <><dt>Fuente</dt><dd><a href={r.fuente}>{new URL(r.fuente).hostname}</a>{r.cita && <> · «{r.cita}»</>}</dd></>}
          <dt>Identificador</dt><dd><code>{r.id}</code></dd>
        </dl>
      )}
    </li>
  )
}

const ANATOMIA: [string, string, string][] = [
  ['id = "gradle.build"', 'Identificador', 'No cambia nunca. Sirve para el historial y para las pruebas.'],
  ['text = "compilacion"', 'Las cinco respuestas', 'Los textos que verá la persona, en español y en inglés. Varias reglas pueden compartirlos.'],
  ['cmd = "gradle build"', 'Cómo se rehace', 'La orden que lo vuelve a crear. Diskspace la enseña, no la ejecuta.'],
  ['base_verdict = "regenerable"', 'Veredicto de partida', 'El más prudente que sea cierto. Desde aquí las comprobaciones solo pueden empeorarlo.'],
  ['source = "https://docs.gradle.org/…"', 'Fuente', 'Documentación oficial. Sin fuente comprobada, la regla explica la carpeta y nunca la propone.'],
  ['quote = "build"', 'Cita', 'Un texto que aparece tal cual en la fuente. Un script la descarga y comprueba que sigue ahí.'],
  ['match = { dir_name = "build",', 'Cómo se reconoce', 'Un nombre corriente como «build» no basta…'],
  ['  requires_any_sibling = ["build.gradle"] }', 'Vecinos', '…así que exige tener al lado un archivo que lo delate.'],
  ['blockers = { open_handles = true,', 'Frenos', 'Si un programa la tiene abierta, pasa a «En uso».'],
  ['  active_days = 7 }', 'Proyecto activo', 'Si el proyecto ha cambiado en la última semana, también.'],
  ['tests = { match = […], no_match = […] }', 'Sus pruebas', 'Rutas que reconoce, rutas parecidas que no y qué la frena. Sin ellas no se admite.'],
]
function Anatomia() {
  const [i, setI] = useState(3)
  return (
    <div className="anatomia">
      <pre className="bloque"><span>[[rule]]</span>{ANATOMIA.map(([c], k) => <button key={c} type="button" aria-pressed={k === i} onClick={() => setI(k)}>{c}</button>)}</pre>
      <div className="cambia" key={i} aria-live="polite"><h3 className="lema">{ANATOMIA[i]![1]}</h3><p>{ANATOMIA[i]![2]}</p></div>
    </div>
  )
}

export function Reglas() {
  const [texto, setTexto] = useState('')
  const [v, setV] = useState<Veredicto | ''>('')
  const [so, setSo] = useState('')
  const lista = datos.reglas.filter((r) => (!v || r.veredicto === v) && (!so || r.sistemas.includes(so)) && (!texto.trim() || plegar(`${r.nombre} ${r.app} ${r.id} ${r.carpeta} ${CATEGORIA[r.categoria]} ${r.rutas.map((x) => x.ruta).join(' ')}`).includes(plegar(texto.trim()))))
  const categorias = [...new Set(lista.map((r) => r.categoria))].sort((a, b) => (CATEGORIA[a] ?? a).localeCompare(CATEGORIA[b] ?? b, 'es'))
  return (
    <>
      <Lienzo />
      <div className="pagina luz">
        <Cabecera actual="reglas/" />
        <main id="contenido" className="catalogo">
          <Titulo nivel={1} clase="gran">{`${datos.reglas.length} minerales conocidos`}</Titulo>
          <p className="entrada">Una regla le dice a Diskspace qué es una carpeta y si se puede retirar. Aquí están todas, sacadas del código. Pulsa una para ver cómo la reconoce y en qué documentación se apoya.</p>
          <div className="cribado">
            <label className="busca">Buscar una regla<input type="search" value={texto} onChange={(e) => setTexto(e.target.value)} placeholder="docker, node_modules, steam…" /></label>
            <div className="fichas" role="group" aria-label="Sistema">{['linux', 'windows', 'macos'].map((s) => <button key={s} type="button" className="ficha" aria-pressed={so === s} onClick={() => setSo(so === s ? '' : s)}>{SO[s]}</button>)}</div>
          </div>
          <div className="fichas" role="group" aria-label="Veredicto de partida">{VEREDICTOS.filter((x) => datos.reglas.some((r) => r.veredicto === x)).map((x) => <button key={x} type="button" className="ficha" aria-pressed={v === x} onClick={() => setV(v === x ? '' : x)}>{NOMBRE_VEREDICTO[x]}</button>)}</div>
          <p aria-live="polite"><b>{lista.length === 1 ? '1 regla' : `${lista.length} reglas`}</b>{lista.length === 0 && '. Prueba con menos filtros o con otra palabra.'}</p>
          {categorias.map((c) => (
            <section key={c} style={{ marginTop: 56 }}>
              <h2 className="lema">{CATEGORIA[c] ?? c}</h2>
              <ul className="muro">{lista.filter((r) => r.categoria === c).map((r) => <Una key={r.id} r={r} />)}</ul>
            </section>
          ))}
          <section style={{ marginTop: 130 }} id="anatomia">
            <Titulo>Una regla por dentro</Titulo>
            <p className="entrada">Son texto, y cualquiera puede proponer una. Pulsa cada línea.</p>
            <Anatomia />
            <p style={{ marginTop: 30 }}>La guía completa está en <a href={`${REPO}/blob/main/docs/CONTRIBUIR.md`}>CONTRIBUIR.md</a>. Una regla nunca puede desproteger nada: la lista protegida se mira antes.</p>
          </section>
        </main>
      </div>
      <Pie />
    </>
  )
}
