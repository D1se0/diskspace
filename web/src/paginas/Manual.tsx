import { useEffect, useRef, useState, type CSSProperties, type ReactNode } from 'react'
import { FAMILIAS, MINERALES, NOMBRE_COSTE, NOMBRE_VEREDICTO, VEREDICTOS, type Mineral, type Veredicto } from '../datos/disco'
import { PRUEBAS } from '../datos/evidencias'
import { datos, descarga, publicada } from '../datos/indice'
import { FILTROS, ORDENES, TOCA, type Orden } from '../datos/ordenes'
import { BASE, Boton, Cabecera, Muestra, REPO, Titulo, useVista } from '../piezas/base'
import { Pie } from '../piezas/Pie'
import { Lienzo } from '../piezas/base'

function Copiar({ texto }: { texto: string }) {
  const [dicho, setDicho] = useState('Copiar')
  return <button type="button" className="ficha" onClick={() => { void navigator.clipboard.writeText(texto).then(() => setDicho('Copiado'), () => setDicho('No he podido')); setTimeout(() => setDicho('Copiar'), 1600) }} aria-live="polite">{dicho}</button>
}
const Orden_ = ({ children }: { children: string }) => <div className="linea-orden"><code>{children}</code><Copiar texto={children} /></div>

/** Monta una orden pulsando opciones. */
function Montador({ o }: { o: Orden }) {
  const [on, setOn] = useState<string[]>([])
  const arg = o.argumento
  const [conArg, setConArg] = useState(!!arg)
  const cola = o.opciones.filter((x) => on.includes(x.marca)).map((x) => (x.valor ? `${x.marca} ${x.ejemplo}` : x.marca))
  const linea = ['diskspace', o.nombre, ...(arg && (conArg || arg.obligatorio) ? [arg.ejemplo] : []), ...cola].join(' ')
  return (
    <div className="montador">
      <div className="linea-orden"><code>{linea.split(' ').map((p, i) => <span key={`${p}${i}`} className="cambia">{p} </span>)}</code><Copiar texto={linea} /></div>
      {(arg && !arg.obligatorio || o.opciones.length > 0) && (
        <div className="fichas" role="group" aria-label={`Opciones de ${o.nombre}`}>
          {arg && !arg.obligatorio && <button type="button" className="ficha mono" aria-pressed={conArg} onClick={() => setConArg(!conArg)}>{arg.nombre}</button>}
          {o.opciones.map((x) => <button key={x.marca} type="button" className="ficha mono" aria-pressed={on.includes(x.marca)} onClick={() => setOn(on.includes(x.marca) ? on.filter((y) => y !== x.marca) : [...on, x.marca])}>{x.marca}</button>)}
        </div>
      )}
    </div>
  )
}
function FichaOrden({ o }: { o: Orden }) {
  return (
    <article id={`orden-${o.nombre}`} className="orden-doc">
      <h3 className="mono">{o.nombre}</h3>
      <p>{o.para}</p>
      <p className="tenue">{TOCA[o.toca]}.</p>
      <Montador o={o} />
      {(o.argumento || o.opciones.length > 0) && (
        <div className="rueda" tabIndex={0} role="region" aria-label={`Parámetros de ${o.nombre}`}>
          <table className="tabla">
            <thead><tr><th>Parámetro</th><th>Qué hace</th><th>Por defecto</th></tr></thead>
            <tbody>
              {o.argumento && <tr><th scope="row"><code>{o.argumento.obligatorio ? `<${o.argumento.nombre}>` : `[${o.argumento.nombre}]`}</code></th><td>{o.argumento.texto}</td><td>{o.argumento.obligatorio ? 'Obligatorio' : 'Opcional'}</td></tr>}
              {o.opciones.map((x) => <tr key={x.marca}><th scope="row"><code>{x.marca}{x.valor ? ` <${x.valor}>` : ''}</code></th><td>{x.texto}</td><td>{x.defecto ? <code>{x.defecto}</code> : x.valor ? '—' : 'Apagado'}</td></tr>)}
            </tbody>
          </table>
        </div>
      )}
      {o.notas.length > 0 && <ul className="puntos">{o.notas.map((n) => <li key={n}>{n}</li>)}</ul>}
    </article>
  )
}

function Buscador() {
  const [v, setV] = useState<Record<string, string>>({ tipo: 'video', tamaño: '>1GB' })
  const [nombre, setNombre] = useState('')
  const [fuera, setFuera] = useState<string[]>([])
  const partes = [nombre.trim(), ...FILTROS.flatMap((f) => (v[f.clave] ? [`${fuera.includes(f.clave) ? '-' : ''}${f.clave}:${v[f.clave]}`] : []))].filter(Boolean)
  const texto = partes.join(' ')
  const linea = `diskspace buscar ${texto.startsWith('-') ? '-- ' : ''}${texto.split(' ').map((p) => (p ? `'${p.replaceAll("'", "'\\''")}'` : '')).join(' ')}`
  return (
    <div className="montador">
      <div className="mandos">
        <label>Nombre<input type="text" value={nombre} onChange={(e) => setNombre(e.target.value)} placeholder="vacaciones" /></label>
        {FILTROS.map((f) => (
          <div key={f.clave} className="mando">
            <label>{f.clave}<select value={v[f.clave] ?? ''} onChange={(e) => setV({ ...v, [f.clave]: e.target.value })}><option value="">Cualquiera</option>{f.valores.map(([k, n]) => <option key={k} value={k}>{n}</option>)}</select></label>
            <button type="button" className="ficha" aria-pressed={fuera.includes(f.clave)} disabled={!v[f.clave]} onClick={() => setFuera(fuera.includes(f.clave) ? fuera.filter((x) => x !== f.clave) : [...fuera, f.clave])}>Excluir<span className="oculto"> {f.clave}</span></button>
          </div>
        ))}
      </div>
      <p className="tenue">En la app:</p>
      <div className="linea-orden"><code>{texto || 'Elige un filtro o escribe un nombre'}</code>{texto && <Copiar texto={texto} />}</div>
      <p className="tenue">En la terminal:</p>
      <div className="linea-orden"><code>{texto ? linea : '…'}</code>{texto && <Copiar texto={linea} />}</div>
    </div>
  )
}

const V = datos.version
interface Sistema { nombre: string; nota: string; archivos: string[]; pasos: [string, string][]; quitar: string }
const INSTALAR: Record<string, Sistema> = {
  windows: { nombre: 'Windows 11', nota: 'Se instala solo para tu usuario, sin permisos de administrador. No lleva un certificado reconocido, así que Windows avisará al abrirlo: pulsa «Más información» y «Ejecutar de todas formas» solo si lo has descargado de aquí. El segundo archivo es para equipos ARM.', archivos: ['_x64-setup.exe', '_arm64-setup.exe'], pasos: [['Ejecuta el instalador', `.\\Diskspace_${V}_x64-setup.exe`]], quitar: 'Configuración › Aplicaciones › Diskspace › Desinstalar' },
  debian: { nombre: 'Debian y Ubuntu', nota: 'Desde Ubuntu 22.04 y Debian 12.', archivos: ['_amd64.deb'], pasos: [['Instala el paquete', `sudo apt install ./Diskspace_${V}_amd64.deb`]], quitar: 'sudo apt remove diskspace' },
  fedora: { nombre: 'Fedora', nota: 'Para equipos x86-64.', archivos: ['.x86_64.rpm'], pasos: [['Instala el paquete', `sudo dnf install ./Diskspace-${V}-1.x86_64.rpm`]], quitar: 'sudo dnf remove diskspace' },
  linux: { nombre: 'Otros Linux', nota: 'Un solo archivo que no se instala.', archivos: ['_amd64.AppImage'], pasos: [['Dale permiso', `chmod +x Diskspace_${V}_amd64.AppImage`], ['Ábrelo', `./Diskspace_${V}_amd64.AppImage`]], quitar: `rm Diskspace_${V}_amd64.AppImage` },
  terminal: { nombre: 'Solo la terminal', nota: 'Un único programa, sin ventana y sin instalación.', archivos: ['terminal-linux-x86_64.tar.gz', 'terminal-windows-x86_64.exe', 'terminal-windows-aarch64.exe'], pasos: [['En Linux, descomprímelo', 'tar -xzf diskspace-terminal-linux-x86_64.tar.gz'], ['Pruébalo', './diskspace capas ~']], quitar: '' },
  macos: { nombre: 'macOS', nota: 'Sin paquete. El soporte es teórico y nadie ha usado la app en un Mac: no la uses allí todavía.', archivos: [], pasos: [], quitar: '' },
  codigo: { nombre: 'Desde el código', nota: 'Necesitas Rust, Node 24 y Docker para los paquetes de escritorio.', archivos: [], pasos: [['Descarga el código', 'git clone https://github.com/D1se0/diskspace && cd diskspace'], ['Prueba la terminal', 'cargo run --release -p diskspace-cli -- capas ~'], ['Crea los paquetes', './scripts/empaquetar.sh linux']], quitar: '' },
}
function Instalar() {
  const [s, setS] = useState('windows')
  const x = INSTALAR[s]!
  const bajar = x.archivos.map(descarga).filter((a) => a !== null)
  return (
    <>
      <div className="fichas" role="group" aria-label="Sistema">{Object.entries(INSTALAR).map(([k, v]) => <button key={k} type="button" className="ficha" aria-pressed={k === s} onClick={() => setS(k)}>{v.nombre}</button>)}</div>
      <div key={s} className="cambia">
        <p>{x.nota}</p>
        {bajar.length > 0 && <div className="botones" style={{ marginBottom: 30 }}>{bajar.map((a) => <Boton key={a.nombre} href={a.direccion}>{a.nombre} · {String(a.mb).replace('.', ',')} MB</Boton>)}</div>}
        {x.pasos.map(([t, o]) => <div key={t}><p className="tenue" style={{ marginTop: 14 }}>{t}</p><Orden_>{o}</Orden_></div>)}
        {x.quitar && <><p className="tenue" style={{ marginTop: 14 }}>Para quitarlo</p><Orden_>{x.quitar}</Orden_></>}
      </div>
    </>
  )
}

const CRATES: [string, string, Mineral][] = [
  ['diskspace-scan', 'Recorre el disco y cuenta el tamaño real, con enlaces duros y archivos dispersos.', 'turquesa'],
  ['diskspace-classify', 'Reconoce qué es cada cosa con las reglas y aplica la lista protegida.', 'malaquita'],
  ['diskspace-evidence', 'Busca quién lo usa, quién lo creó, el estado de Git y los paquetes instalados.', 'azufre'],
  ['diskspace-clean', 'Plan, papelera, restauración y borrado. La única que toca tus archivos.', 'cobre'],
  ['diskspace-store', 'Guarda el historial en SQLite.', 'basalto'],
]
function Tuberia() {
  const [i, setI] = useState(0)
  return (
    <div className="tuberia">
      <div className="tubo" role="group" aria-label="Piezas del motor">
        {CRATES.map(([n, , m], k) => <button key={n} type="button" aria-pressed={k === i} onClick={() => setI(k)} style={{ '--c': MINERALES[m], '--i': k } as CSSProperties}><span className="mono">{n.replace('diskspace-', '')}</span></button>)}
        <span className="grano" aria-hidden="true" /><span className="grano dos" aria-hidden="true" /><span className="grano tres" aria-hidden="true" />
      </div>
      <p className="cambia" key={i} aria-live="polite"><b className="mono">{CRATES[i]![0]}</b>. {CRATES[i]![1]}</p>
    </div>
  )
}

const Tabla = ({ cab, filas, nombre }: { cab: string[]; filas: ReactNode[][]; nombre: string }) => (
  <div className="rueda" tabIndex={0} role="region" aria-label={nombre}><table className="tabla"><thead><tr>{cab.map((c) => <th key={c}>{c}</th>)}</tr></thead><tbody>{filas.map((f, i) => <tr key={i}>{f.map((c, k) => (k ? <td key={k}>{c}</td> : <th key={k} scope="row">{c}</th>))}</tr>)}</tbody></table></div>
)
const T = (id: string, nombre: string, mineral: Mineral, textura: Veredicto, peso: number, cuerpo: ReactNode) => ({ id, nombre, mineral, textura, peso, cuerpo })

const CAPITULOS = [
  T('que-es', 'Qué es', 'azurita', 'decide-tu', 2, <>
    <p className="entrada">Diskspace es una aplicación de escritorio y una orden de terminal. Analiza el disco, explica qué es cada cosa y ayuda a liberar espacio sin romper nada.</p>
    <p>No enseña carpetas sueltas: las reúne en <b>capas que significan algo</b>, como «dependencias de 14 proyectos de Node». De cada una responde cinco preguntas: qué es, qué pasa si la borras, si puedes recuperarla, cuánto espacio ganas, y quién la creó y la usa.</p>
    <h3>Lo que no hace</h3>
    <ul className="puntos"><li>No borra nada sin que lo revises y lo confirmes.</li><li>No marca lo desconocido como seguro.</li><li>No «acelera» el equipo ni limpia el registro de Windows.</li><li>No envía nada de lo que ve en tu disco.</li></ul>
    <h3>Dónde funciona</h3>
    <Tabla nombre="Sistemas" cab={['Sistema', 'Estado']} filas={[['Linux x86-64', 'Probado, con paquetes .deb, .rpm y AppImage'], ['Windows 11 x64', 'Probado, con instalador'], ['Windows 11 ARM64', 'Hay instalador, sin ejecutar'], ['macOS', 'Teórico: sin probar en un Mac']]} />
  </>),
  T('instalar', 'Instalar', 'malaquita', 'regenerable', 3, <>
    <p className="aviso-doc">{publicada ? <>La última versión es la {publicada.nombre.replace(/^v/, '')}. <a href={publicada.direccion}>Notas y todos los archivos</a></> : 'Todavía no hay descargas públicas. Hasta entonces, los paquetes se crean desde el código.'}</p>
    <Instalar />
    <p style={{ marginTop: 20 }}>Desinstalar <b>no borra</b> el historial ni los ajustes: con ellos se devuelve lo que siga en la papelera. En Windows hay una casilla para borrarlos. En <a href="#privacidad">Privacidad</a> se explica dónde están.</p>
    <p>La terminal es un archivo aparte, para quien no necesite la ventana.</p>
  </>),
  T('empezar', 'Primer análisis', 'azufre', 'listo', 2, <>
    <ol className="pasos">
      <li><b>Elige qué quieres entender.</b> Tu carpeta personal, un disco completo o una carpeta concreta.</li>
      <li><b>Pulsa «Analizar».</b> Las capas aparecen mientras lee. Puedes pausar o detener. Si lo detienes, faltan datos y nada sale como «Listo».</li>
      <li><b>Mira el titular.</b> Dice cuánto puedes recuperar sin tocar nada tuyo.</li>
      <li><b>Abre las capas más gruesas.</b> Cada una tiene su ficha.</li>
      <li><b>Pulsa «Revisar la propuesta».</b> Verás la lista completa antes de mover nada.</li>
    </ol>
    <p>Si una carpeta no se puede leer por falta de permiso, Diskspace lo dice y protege lo que la contiene. No hace falta abrirlo como administrador.</p>
    <p>Pasada una hora, avisa de que el resultado es viejo y ofrece repetirlo.</p>
  </>),
  T('mapa', 'Leer el mapa', 'amatista', 'decide-tu', 3, <>
    <p>Cada columna es una zona del disco, cortada como una muestra de terreno.</p>
    <Tabla nombre="Rasgos del mapa" cab={['Rasgo', 'Qué dice']} filas={[['Profundidad', 'Antigüedad. Lo reciente está arriba y las líneas unen la misma fecha en todas las columnas.'], ['Grosor', 'Tamaño. Las capas más finas se juntan al fondo en «Sedimento fino», que se puede abrir.'], ['Textura', 'Veredicto: si se puede retirar.'], ['Color', 'Tipo de contenido.'], ['Grieta en el borde', 'Hay algo que no se pudo comprobar.'], ['Silueta discontinua', 'Está en la bandeja, pendiente de que confirmes.']]} />
    <h3>Los siete colores</h3>
    <ul className="colores">{(Object.keys(FAMILIAS) as Mineral[]).map((m) => <li key={m}><Muestra textura="decide-tu" mineral={m} w={52} h={40} /><span>{FAMILIAS[m]}</span></li>)}</ul>
    <h3>Las siete zonas</h3>
    <p>Desarrollo, fotos y vídeo, aplicaciones, juegos, sistema, descargas y documentos.</p>
    <p>El botón «Lista» muestra lo mismo en una tabla que se ordena por nombre, tamaño, veredicto o fecha.</p>
  </>),
  T('veredictos', 'Los veredictos', 'cobre', 'en-uso', 3, <>
    <p>Hay cinco, de menor a mayor cautela. Si dos comprobaciones no coinciden, gana la más prudente.</p>
    <ul className="colores una">{VEREDICTOS.map((v, i) => <li key={v}><Muestra textura={v} mineral={(['azufre', 'malaquita', 'amatista', 'azurita', 'basalto'] as const)[i]!} w={74} h={56} /><span><b>{NOMBRE_VEREDICTO[v]}</b><br />{['Una regla comprobada lo reconoce y no he encontrado nada que lo necesite.', 'Se puede recuperar, pero cuesta tiempo o descarga.', 'Es contenido tuyo o único, o no lo reconozco. Tú decides.', 'Algo lo usa o depende de ello. Puedes quitar el bloqueo desde su ficha.', 'Diskspace no lo borra nunca.'][i]}</span></li>)}</ul>
    <h3>Las nueve comprobaciones</h3>
    <Tabla nombre="Comprobaciones" cab={['Comprobación', 'A favor', 'En contra', 'No comprobable']} filas={PRUEBAS.map((p) => [p.nombre, p.favor, p.contra, p.duda])} />
    <p style={{ marginTop: 20 }}>Ninguna puede mejorar un veredicto. Lo que no se puede comprobar cuenta en contra, y sin una regla que lo reconozca nada sale como «Listo».</p>
  </>),
  T('retirar', 'Retirar y deshacer', 'azufre', 'listo', 4, <>
    <ol className="pasos">
      <li><b>Bandeja.</b> Añade capas con Espacio o desde su ficha. Si algo está en uso, su ficha explica por qué y ofrece quitar el bloqueo. Lo protegido no se puede añadir.</li>
      <li><b>Revisión.</b> Ves cada elemento, cuánto ocupa y qué se queda fuera y por qué. Aún no se ha tocado nada.</li>
      <li><b>Mover a la papelera.</b> Antes de mover cada elemento se repiten las comprobaciones. Si algo ha cambiado, se omite y se dice.</li>
      <li><b>Deshacer.</b> Todo vuelve a su sitio. Si hay otra cosa allí, no la sobrescribe: ofrece restaurar con otro nombre.</li>
      <li><b>Vaciar lo movido.</b> Borra solo lo que movió Diskspace. Aquí es cuando el espacio vuelve.</li>
    </ol>
    <h3>Borrar para siempre</h3>
    <p>Es otra acción, con su propia confirmación: hay que mantener pulsado el botón un segundo y medio, o pulsar Intro dos veces. Si hay contenido tuyo, antes hay que leer los riesgos y desbloquearlo. Vale solo para esa operación.</p>
    <p>En discos sin papelera, como FAT y exFAT en Windows, o si algo no cabe en ella, es la única opción, y Diskspace lo avisa.</p>
    <h3>Limpieza oficial</h3>
    <p>Algunas cosas se limpian mejor con el programa que las creó, como <code>apt-get clean</code> o <code>brew cleanup</code>. Diskspace enseña la orden y no la ejecuta.</p>
    <h3>Por qué algo no se movió</h3>
    <Tabla nombre="Motivos" cab={['Motivo', 'Qué hacer']} filas={[['Está protegido, o contiene algo que lo está', 'Nada: es así a propósito.'], ['Un programa lo está usando', 'Ciérralo y repite.'], ['Ha cambiado desde que lo revisaste', 'Vuelve a revisarlo.'], ['El sistema no me da permiso', 'No es de tu usuario.'], ['Parte de su contenido está en otro disco', 'Retira esa parte por separado.'], ['No quedaría ninguna copia', 'Era un duplicado y su pareja ya no está o ya no es igual.'], ['Su disco no está conectado', 'Conéctalo y vuelve a abrir Diskspace.']]} />
  </>),
  T('secciones', 'Las nueve secciones', 'turquesa', 'regenerable', 4, <>
    <Tabla nombre="Secciones" cab={['Sección', 'Para qué sirve']} filas={[
      ['Disco', 'El mapa y la lista, con las fichas y la bandeja.'],
      ['Reunir espacio', 'Dices cuánto necesitas. Agota lo que está listo y después lo regenerable, por coste: sin coste, descarga, generarlo, y lo que cuesta bastante. Lo personal no entra.'],
      ['Buscar', <>Por nombre y con filtros. Se abre con <kbd>Ctrl</kbd> <kbd>F</kbd>.</>],
      ['Duplicados', 'Compara el tamaño y después el contenido completo, desde 1 MB. No marca nada de antemano, sugiere cuál conservar y siempre deja una copia.'],
      ['Proyectos', 'Tus proyectos de programación: qué pueden volver a crear y si tienen trabajo sin guardar o sin enviar en Git.'],
      ['Qué ha crecido', 'La diferencia con un análisis anterior. Guarda los 4 últimos y uno por día hasta 30.'],
      ['Historial', 'Lo retirado, el motivo, las comprobaciones de entonces y si se puede restaurar. Se puede guardar una copia.'],
      ['Ignorados', 'Lo que pediste no volver a sugerir. Ignorar no es proteger: lo puedes elegir a mano.'],
      ['Informe', 'En HTML, CSV o JSON. Por defecto oculta rutas y nombres propios.'],
    ]} />
    <h3>El coste de recuperar</h3>
    <p>«Reunir espacio» ordena con esta escala: {NOMBRE_COSTE.map((n) => n.toLowerCase()).join('; ')}.</p>
  </>),
  T('busqueda', 'Buscar', 'azurita', 'en-uso', 3, <>
    <p>Escribe palabras, filtros o las dos cosas. Se cumplen todos a la vez. No importan las mayúsculas ni las tildes.</p>
    <Buscador />
    <Tabla nombre="Filtros" cab={['Filtro', 'En inglés', 'Valores']} filas={FILTROS.map((f) => [<code key="c">{f.clave}:</code>, <code key="i">{f.ingles}:</code>, <>{f.texto} <span className="mono tenue">{f.valores.map(([v]) => v).join(' ')}</span></>])} />
    <ul className="puntos" style={{ marginTop: 20 }}>
      <li>Un <code>-</code> delante excluye: <code>-tipo:foto</code>.</li>
      <li>Las comillas unen palabras: <code>"mis cosas"</code>.</li>
      <li>Comparadores: <code>&gt;</code>, <code>&gt;=</code>, <code>&lt;</code> y <code>&lt;=</code>.</li>
      <li>Las carpetas solo salen si las pides por nombre o con <code>tipo:carpeta</code>.</li>
      <li>Un filtro que no se entiende no se aplica, y se avisa.</li>
    </ul>
  </>),
  T('terminal', 'La terminal', 'basalto', 'protegido', 12, <>
    <p>La orden <code>diskspace</code> hace lo mismo que la app y comparte con ella el historial. Nunca se conecta a internet y no cambia nada sin <code>--confirmar</code>.</p>
    <nav className="fichas" aria-label="Órdenes">{ORDENES.map((o) => <a key={o.nombre} className="ficha mono" href={`#orden-${o.nombre}`}>{o.nombre}</a>)}</nav>
    <p>Pulsa las opciones de cada orden para montarla y copiarla.</p>
    {ORDENES.map((o) => <FichaOrden key={o.nombre} o={o} />)}
    <h3 id="codigos">Códigos de salida</h3>
    <Tabla nombre="Códigos de salida" cab={['Código', 'Significado']} filas={[[<code key="0">0</code>, 'Todo ha ido bien.'], [<code key="1">1</code>, 'Algo se quedó sin hacer, o «plan --free» no llegó a la cantidad.'], [<code key="2">2</code>, 'No se ha podido: ruta que no existe, plan desconocido u orden mal escrita.'], [<code key="130">130</code>, 'Lo has detenido con Ctrl C.']]} />
    <h3>Usarlo en un script</h3>
    <p>Todas las órdenes que muestran datos admiten <code>--json</code>. Este ejemplo prepara el plan y lo deja sin aplicar:</p>
    <pre className="bloque" tabIndex={0}>{`if diskspace plan --free 20GB ~ > plan.txt; then\n  echo "Hay plan. Revísalo en plan.txt"\nelse\n  echo "No llega a 20 GB sin tocar lo tuyo"\nfi`}</pre>
    <h3>Otra carpeta de datos</h3>
    <p>La variable <code>DISKSPACE_DATOS</code> cambia dónde se guarda el historial. Sirve para pruebas o para llevarlo en una memoria USB.</p>
  </>),
  T('teclado', 'Teclado y ajustes', 'amatista', 'decide-tu', 3, <>
    <Tabla nombre="Atajos" cab={['Tecla', 'Qué hace']} filas={[[<kbd key="f">Flechas</kbd>, 'Moverse por el mapa o por la lista'], [<kbd key="i">Intro</kbd>, 'Abrir la capa'], [<kbd key="e">Espacio</kbd>, 'Añadirla a la bandeja o quitarla'], [<kbd key="k">I</kbd>, 'Ver su ficha'], [<kbd key="x">Escape</kbd>, 'Volver o cerrar'], [<><kbd>Ctrl</kbd> <kbd>F</kbd></>, 'Buscar'], [<><kbd>Ctrl</kbd> <kbd>+</kbd> <kbd>−</kbd> <kbd>0</kbd></>, 'Tamaño del texto. En Mac, con Cmd']]} />
    <h3>Ajustes</h3>
    <Tabla nombre="Ajustes" cab={['Ajuste', 'Opciones']} filas={[['Tema', 'El del sistema, claro u oscuro'], ['Idioma', 'Español o inglés'], ['Tamaño del texto', 'Del 100 al 200 %. Amplía toda la ventana'], ['Buscar versiones nuevas al abrir', 'Activado o desactivado']]} />
    <h3>Accesibilidad</h3>
    <p>El mapa es un árbol para los lectores de pantalla y todo se puede hacer con el teclado. Se ha recorrido con Orca, en Linux. Respeta el alto contraste y la preferencia de menos movimiento del sistema. NVDA y VoiceOver están sin probar.</p>
  </>),
  T('privacidad', 'Privacidad y datos', 'malaquita', 'regenerable', 3, <>
    <p><b>Todo se procesa en tu equipo.</b> No hay cuentas, telemetría, anuncios ni informes de fallos automáticos.</p>
    <h3>La única conexión</h3>
    <p>Si la versión instalada admite actualizaciones, pregunta como mucho una vez al día si hay una nueva. Descarga un archivo público, igual para todo el mundo. La petición no lleva tu versión, tu nombre ni nada de tu disco. Como en cualquier descarga, el servidor ve tu dirección IP. Se desactiva en Ajustes.</p>
    <h3>Dónde guarda sus datos</h3>
    <Tabla nombre="Carpetas" cab={['Sistema', 'Carpeta']} filas={[['Linux', <code key="l">~/.local/share/app.diskspace.desktop</code>], ['Windows', <code key="w">%LOCALAPPDATA%\app.diskspace.desktop</code>], ['macOS', <code key="m">~/Library/Application Support/app.diskspace.desktop</code>]]} />
    <p style={{ marginTop: 20 }}>Ahí están el historial, los tamaños de los análisis anteriores, lo ignorado y tus ajustes. Antes de borrar esa carpeta, vacía o recupera lo que Diskspace tenga en la papelera.</p>
    <h3>Qué lee</h3>
    <p>Nombres, tamaños y fechas. Solo abre el contenido de archivos en estos casos:</p>
    <ul className="puntos"><li>Servicios, menús, tareas programadas y archivos de arranque, para saber quién usa cada cosa.</li><li>Archivos del mismo tamaño, cuando pides buscar duplicados.</li><li>Algunos archivos de Git, para saber si tu trabajo está a salvo.</li></ul>
    <p>Lo que solo está en la nube no se abre ni se descarga.</p>
  </>),
  T('seguridad', 'Seguridad', 'cobre', 'en-uso', 4, <>
    <ul className="puntos"><li>Se toca solo lo revisado. Si algo cambia entre la revisión y la acción, se omite.</li><li>La interfaz no puede pedir que se borre una ruta: solo envía el número de un plan que el motor vuelve a comprobar.</li><li>Nada se ejecuta a partir de tu disco. Los repositorios y las configuraciones se leen como datos.</li><li>Una actualización solo se instala si lleva la firma de Diskspace.</li></ul>
    <h3>Lo que nunca borra</h3>
    <Tabla nombre="Lista protegida" cab={['Qué', 'Por ejemplo']} filas={[
      ['La raíz de un disco y tu carpeta personal entera', <code key="1">/ ~</code>], ['Lo de otras personas del equipo', <code key="2">/home/otra</code>],
      ['El sistema y los programas instalados', <code key="3">/usr /etc C:\Windows</code>], ['Claves y contraseñas', <code key="4">.ssh .gnupg .aws *.kdbx</code>],
      ['Perfiles de navegador', <code key="5">.mozilla google-chrome</code>], ['Correo', <code key="6">.thunderbird *.pst</code>], ['El interior de una biblioteca de fotos', 'Fotos de macOS y similares'],
      ['El historial de un repositorio Git', <code key="8">.git</code>], ['Los datos de Diskspace', 'Su historial'], ['Lo que no se sabe dónde está de verdad', 'Enlaces que no se resuelven'],
    ]} />
    <p style={{ marginTop: 20 }}>Esta lista está escrita en el programa, manda sobre cualquier regla y no se puede desactivar.</p>
    <h3>Comprobar una descarga</h3>
    <Orden_>sha256sum --check --ignore-missing SHA256SUMS</Orden_>
    <h3>Avisar de un fallo</h3>
    <p>Si puede hacer perder archivos, usa el aviso privado del <a href={`${REPO}/security`}>repositorio</a>, no una incidencia pública. No envíes rutas ni archivos personales.</p>
  </>),
  T('motor', 'Cómo está hecha', 'azurita', 'en-uso', 3, <>
    <p>Rust hace todo el trabajo. La interfaz, con Svelte y Canvas dentro de Tauri, pinta y pide: no decide qué se puede borrar.</p>
    <Tuberia />
    <p>Otras piezas: <code>core</code> tiene los tipos y el motor de veredictos; <code>platform</code>, todo lo que cambia entre sistemas; <code>dupes</code>, los duplicados; <code>sesion</code> une todo para la app y la terminal.</p>
    <h3>Las reglas</h3>
    <p>Qué es cada carpeta lo dicen {datos.reglas.length} reglas. Cada una cita su documentación oficial y un script comprueba que la cita sigue ahí. <a href={`${BASE}reglas/`}>Recorre el catálogo completo</a>.</p>
    <h3>Barreras automáticas</h3>
    <ul className="puntos"><li>Solo <code>diskspace-clean</code> puede borrar, mover o modificar archivos. Lo vigilan el compilador y un script.</li><li>Solo la app usa la red, y una prueba anota todas sus conexiones.</li><li>Toda prueba de borrado ocurre en carpetas desechables o en discos en memoria.</li></ul>
  </>),
  T('problemas', 'Preguntas frecuentes', 'turquesa', 'decide-tu', 4, <>
    {([
      ['He movido cosas y el espacio libre no cambia', 'Siguen en la papelera. El espacio vuelve al vaciarla, desde Diskspace o desde el sistema. Si el disco usa instantáneas, puede tardar hasta que caduquen.'],
      ['¿Por qué dice «hasta» 22 GB?', 'Porque parte de esos datos comparte espacio con otros, y la cifra exacta no se puede calcular. Es un máximo.'],
      ['¿Por qué casi nada sale como «Listo»?', 'Porque hace falta una regla comprobada y ningún resultado en contra. Si has detenido el análisis, nada sale como «Listo»: faltan datos.'],
      ['Hay ubicaciones que no pudo leer', 'Son de otro usuario o del sistema. Lo que las contiene queda protegido, porque podría esconder algo importante.'],
      ['Diskspace se cerró a mitad', 'Vuelve a abrirlo. Compara su historial con el disco y te dice dónde está cada cosa.'],
      ['¿Puedo borrar su carpeta de datos?', 'Sí, pero antes vacía o recupera lo que tenga en la papelera. Sin historial no sabrá devolverlo, aunque podrás hacerlo desde la papelera del sistema.'],
      ['¿Sirve para acelerar el equipo?', 'No. Libera espacio, y eso solo se nota si el disco estaba casi lleno.'],
    ] as const).map(([p, r]) => <details key={p}><summary>{p}</summary><p>{r}</p></details>)}
  </>),
]

function Capitulo({ c, n }: { c: (typeof CAPITULOS)[number]; n: number }) {
  const ref = useVista<HTMLElement>()
  return (
    <section ref={ref} id={c.id} className="capitulo" style={{ '--ancho': `${118 - n * 3.6}%`, '--c': MINERALES[c.mineral] } as CSSProperties}>
      <div className="veta-cap" aria-hidden="true"><Muestra textura={c.textura} mineral={c.mineral} w={92} h={70} /></div>
      <Titulo>{c.nombre}</Titulo>
      {c.cuerpo}
    </section>
  )
}

export function Manual() {
  const [n, setN] = useState(0)
  const [noche, setNoche] = useState(false)
  const [filtro, setFiltro] = useState('')
  const [hallados, setHallados] = useState<string[] | null>(null)
  const cuerpo = useRef<HTMLDivElement>(null)
  useEffect(() => { setNoche(localStorage.getItem('manual-noche') === '1') }, [])
  useEffect(() => {
    let pedido = 0
    const mirar = () => { pedido = 0; let k = 0; CAPITULOS.forEach((c, i) => { if ((document.getElementById(c.id)?.getBoundingClientRect().top ?? 9e9) < innerHeight * 0.4) k = i }); setN(k) }
    const f = () => { pedido ||= requestAnimationFrame(mirar) }
    mirar()
    addEventListener('scroll', f, { passive: true })
    return () => { removeEventListener('scroll', f); cancelAnimationFrame(pedido) }
  }, [])
  const buscar = (t: string) => {
    setFiltro(t)
    const q = t.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase().trim()
    setHallados(q.length < 2 ? null : CAPITULOS.filter((c) => document.getElementById(c.id)?.textContent?.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase().includes(q)).map((c) => c.id))
  }
  return (
    <>
      <Lienzo />
      <div className={`pagina ${noche ? 'noche' : 'luz'}`}>
        <Cabecera actual="manual/" />
        <div className="manual">
          <aside>
            <label className="busca">Buscar en el manual<input type="search" value={filtro} onChange={(e) => buscar(e.target.value)} placeholder="papelera, --json…" /></label>
            <p className="oculto" aria-live="polite">{hallados ? `${hallados.length} capítulos` : ''}</p>
            <nav aria-label="Capítulos"><ol className="pila">
              {CAPITULOS.map((c, i) => (
                <li key={c.id} style={{ '--peso': c.peso, '--c': MINERALES[c.mineral] } as CSSProperties} className={hallados && !hallados.includes(c.id) ? 'fuera' : ''}>
                  <a href={`#${c.id}`} aria-current={i === n ? 'true' : undefined}>{c.nombre}</a>
                </li>
              ))}
            </ol></nav>
            <button type="button" className="ficha" aria-pressed={noche} onClick={() => { setNoche(!noche); localStorage.setItem('manual-noche', noche ? '0' : '1') }}>Leer a oscuras</button>
          </aside>
          <main id="contenido" ref={cuerpo}>
            <Titulo nivel={1} clase="gran">Manual de Diskspace</Titulo>
            <p className="entrada">Versión {datos.version}. Todo lo que hace, cada opción y cada parámetro.</p>
            {CAPITULOS.map((c, i) => <Capitulo key={c.id} c={c} n={i} />)}
          </main>
        </div>
      </div>
      <Pie />
    </>
  )
}
