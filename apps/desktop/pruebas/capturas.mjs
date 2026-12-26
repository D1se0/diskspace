// Matriz visual con datos deterministas. Uso: node pruebas/capturas.mjs <destino> [filtro]
// `PARTE=1/3` hace solo un tercio, para repartir el trabajo entre procesos.
// Pantallas principales: ventana × tema. El resto de ejes, por pares.
import { mkdirSync } from 'node:fs'
import { capa, navegador, pagina, servir } from './util.mjs'

const destino = process.argv[2] ?? 'capturas'
const filtro = process.argv[3] ?? ''
mkdirSync(destino, { recursive: true })
const pausa = (p) => p.waitForTimeout(180)
const primera = (p, i = 0) => p.locator('.capa').nth(i)

const ir = async (p, seccion) => { await p.locator(`[data-seccion=${seccion}]`).click(); await p.waitForTimeout(400) }
const copias = async (p) => { await ir(p, 'copias'); await p.locator('.pedir .boton').click(); await p.locator('.hoja header .enlace').first().click() }

const PANTALLAS = {
  mapa: async () => {},
  abierta: async (p) => { await primera(p, 4).focus(); await p.keyboard.press('Enter'); await pausa(p); await p.mouse.move(700, 60) },
  ficha: async (p) => { await primera(p, 4).click() },
  bandeja: async (p) => { for (const i of [1, 2, 3, 5]) { await primera(p, i).focus(); await p.keyboard.press('Space') } },
  revision: async (p) => { await proponer(p) },
  pegas: async (p) => { await proponer(p); await p.locator('.revision li .enlace').nth(1).click(); await p.locator('.lista').evaluate((e) => (e.scrollTop = e.scrollHeight)) },
  siempre: async (p) => { await proponer(p); await p.locator('.siempre summary').click(); await p.locator('.mantener').focus(); await p.keyboard.press('Enter'); await p.locator('.orden').evaluate((e) => (e.scrollTop = e.scrollHeight)) },
  moviendo: async (p) => { await proponer(p); await mover(p); await p.waitForTimeout(700) },
  resultado: async (p) => { await proponer(p); await mover(p); await p.waitForSelector('.desenlace'); await p.waitForTimeout(300) },
  exitoparcial: async (p) => { await proponer(p); await mover(p); await p.waitForSelector('.desenlace details') },
  vaciar: async (p) => { await proponer(p); await mover(p); await p.locator('.desenlace .botones .enlace').first().click() },
  borrado: async (p) => { await proponer(p); await p.locator('.siempre summary').click(); await p.locator('.mantener').focus(); await p.keyboard.press('Enter'); await p.waitForTimeout(500); await p.keyboard.press('Enter'); await p.waitForSelector('.desenlace') },
  ocupado: async (p) => { await proponer(p); await mover(p); await p.waitForTimeout(1200); await p.locator('.desenlace .boton').first().click(); await p.waitForSelector('.desenlace details') },
  rechazo: async (p) => { await proponer(p); await mover(p); await p.waitForSelector('.rechazo') },
  ajustes: async (p) => { await p.locator('.ajustes .abre').click() },
  aviso: async () => {},
  actualizacion: async (p) => { await p.locator('.aviso').waitFor() },
  novedades: async (p) => { await p.locator('.aviso summary').click() },
  descargando: async (p) => { await p.locator('.aviso .boton').click(); await p.getByText(/(Descargando|Downloading|D.sc.rg.nd.).*84/).waitFor() },
  firma: async (p) => { await p.locator('.aviso .boton').click(); await p.locator('.aviso .boton').waitFor() },
  version: async (p) => { await p.locator('.ajustes .abre').click(); await p.locator('.version .enlace').click() },
  sinregistro: async () => {},
  historial: async (p) => { await p.locator('.aviso .boton').click(); await p.locator('.pruebas summary').first().click() },
  objetivo: async (p) => { await ir(p, 'objetivo') },
  nollega: async (p) => { await ir(p, 'objetivo'); await p.locator('input[type=number]').fill('300'); await p.waitForTimeout(500) },
  buscar: async (p) => { await ir(p, 'buscar') },
  sinresultados: async (p) => { await ir(p, 'buscar'); await p.locator('search input').first().fill('zzz color:rojo'); await p.waitForTimeout(400) },
  hallazgo: async (p) => { await ir(p, 'buscar'); await p.locator('.lista').focus(); await p.keyboard.press('Space'); await p.keyboard.press('i') },
  copiasvacia: async (p) => { await ir(p, 'copias') },
  comparando: async (p) => { await ir(p, 'copias'); await p.locator('.pedir .boton').click(); await p.waitForTimeout(800) },
  copias: async (p) => { await copias(p) },
  copiasavisos: async (p) => { await copias(p) },
  plancopias: async (p) => { await copias(p); await p.locator('footer .principal').click(); await p.waitForSelector('.revision') },
  proyectos: async (p) => { await ir(p, 'proyectos') },
  crecido: async (p) => { await ir(p, 'crecido') },
  primeravez: async (p) => { await ir(p, 'crecido') },
  ignorados: async (p) => { await primera(p, 4).click(); await p.locator('.ficha footer .enlace').click(); await p.keyboard.press('Escape'); await ir(p, 'ignorados') },
  informe: async (p) => { await ir(p, 'informe'); await p.locator('form .principal').click() },
  viejo: async () => {},
  desconexion: async (p) => { await analizar(p); await p.waitForSelector('.desglose', { timeout: 9000 }) },
  historialvacio: async (p) => { await p.locator('[data-seccion=historial]').click(); await p.waitForSelector('.historial') },
  lista: async () => {},
  leyenda: async () => {},
  filtro: async (p) => { await p.locator('.desglose button').first().click() },
  eleccion: async () => {},
  leyendo: async (p) => { await analizar(p); await p.waitForTimeout(2600) },
  pausada: async (p) => { await analizar(p); await p.waitForTimeout(1500); await p.getByRole('button', { name: /^(Pausar|Pause|P.u|P.û)/ }).click(); await p.waitForTimeout(500) },
  parcial: async (p) => { await analizar(p); await p.waitForTimeout(1500); await p.locator('.acciones .boton').nth(1).click(); await p.waitForSelector('.desglose') },
  problemas: async (p) => { await analizar(p); await p.waitForSelector('details.nota', { timeout: 9000 }); await p.locator('details.nota summary').click() },
  foco: async (p) => { await primera(p, 0).focus(); await p.keyboard.press('ArrowDown'); await p.keyboard.press('ArrowRight') },
}
const proponer = async (p) => {
  if (await p.locator('.acciones .principal').count()) await p.locator('.acciones .principal').click()
  else {
    // Sin nada listo, se elige a mano todo lo que se deje.
    for (const c of await p.locator('.capa').all()) { await c.focus(); await p.keyboard.press('Space') }
    await p.locator('.bandeja footer .principal').click()
  } await p.waitForSelector('.revision') }
const mover = (p) => p.locator('.orden .principal').click()
const PERCANCE = { actualizacion: 'actualizacion', novedades: 'actualizacion', descargando: 'actualizacion', firma: 'firma', version: 'al-dia', ajustes: 'ampliable', nollega: 'pegas', comparando: 'copias-lentas', copiasavisos: 'pegas', primeravez: 'primera-vez', viejo: 'viejo', desconexion: 'desconexion', pegas: 'pegas', moviendo: 'lenta', exitoparcial: 'parcial', ocupado: 'ocupado', rechazo: 'lleno', aviso: 'cierre', sinregistro: 'sin-registro', historial: 'cierre' }
const analizar = (p) => p.locator('.eleccion li button').nth(1).click()
const VENTANAS = [[900, 600], [1280, 800], [1440, 900], [1920, 1080], [2560, 1440]]
const casos = []
const caso = (pantalla, o = {}) => casos.push({ pantalla, ...o })
for (const [ancho, alto] of VENTANAS) for (const tema of ['claro', 'oscuro'])
  for (const pantalla of ['mapa', 'abierta', 'lista']) caso(pantalla, { ancho, alto, tema })
VENTANAS.forEach(([ancho, alto], i) => ['ficha', 'bandeja', 'resultado', 'leyenda', 'filtro', 'foco'].forEach((pantalla, j) =>
  caso(pantalla, { ancho, alto, tema: (i + j) % 2 ? 'oscuro' : 'claro', idioma: ['es', 'en', 'pseudo'][(i + j) % 3] })))
for (const pantalla of ['mapa', 'abierta', 'ficha', 'bandeja', 'lista', 'leyenda']) {
  caso(pantalla, { contraste: true })
  caso(pantalla, { idioma: 'pseudo', ancho: 900, alto: 600 })
  caso(pantalla, { idioma: 'en', ancho: 1280, alto: 800 })
}
for (const datos of ['vacio', 'un-archivo', 'gigante', 'nombres', 'extremo']) {
  for (const pantalla of ['mapa', 'lista']) caso(pantalla, { datos, ancho: 1280, alto: 800 })
  caso('mapa', { datos, ancho: 900, alto: 600, tema: 'oscuro' })
}
for (const [ancho, alto] of [[900, 600], [1440, 900], [2560, 1440]]) for (const tema of ['claro', 'oscuro'])
  for (const pantalla of ['eleccion', 'leyendo', 'problemas']) caso(pantalla, { ancho, alto, tema, escena: pantalla === 'leyendo' ? 'quieta' : '' })
for (const idioma of ['en', 'pseudo']) for (const pantalla of ['eleccion', 'pausada', 'parcial', 'problemas']) caso(pantalla, { ancho: 900, alto: 600, idioma, escena: '' })
for (const pantalla of ['eleccion', 'leyendo', 'parcial']) caso(pantalla, { contraste: true, escena: pantalla === 'leyendo' ? 'quieta' : '' })
// Limpieza: las pantallas propias en cada ventana y tema; los demás estados, por pares.
for (const [ancho, alto] of VENTANAS) for (const tema of ['claro', 'oscuro']) for (const pantalla of ['revision', 'historial']) caso(pantalla, { ancho, alto, tema })
VENTANAS.forEach(([ancho, alto], i) => ['pegas', 'siempre', 'moviendo', 'exitoparcial', 'vaciar', 'borrado', 'ocupado', 'rechazo', 'aviso', 'sinregistro', 'historialvacio'].forEach((pantalla, j) =>
  caso(pantalla, { ancho, alto, tema: (i + j) % 2 ? 'oscuro' : 'claro', idioma: ['es', 'en', 'pseudo'][(i + j) % 3] })))
for (const pantalla of ['revision', 'pegas', 'siempre', 'moviendo', 'exitoparcial', 'historial', 'aviso']) {
  caso(pantalla, { contraste: true })
  caso(pantalla, { idioma: 'pseudo', ancho: 900, alto: 600 })
}
for (const datos of ['nombres', 'extremo']) caso('revision', { datos, ancho: 1280, alto: 800 })
// Producto: cada sección en cada ventana, y sus demás estados por pares.
const SECCIONES = ['objetivo', 'buscar', 'copias', 'proyectos', 'crecido']
VENTANAS.forEach(([ancho, alto], i) => SECCIONES.forEach((pantalla, j) => ['claro', 'oscuro'].forEach((tema, k) => caso(pantalla, { ancho, alto, tema, idioma: k ? ['es', 'en', 'pseudo'][(i + j) % 3] : 'es' }))))
VENTANAS.forEach(([ancho, alto], i) => ['nollega', 'sinresultados', 'hallazgo', 'copiasvacia', 'comparando', 'copiasavisos', 'plancopias', 'primeravez', 'ignorados', 'informe', 'viejo'].forEach((pantalla, j) =>
  caso(pantalla, { ancho, alto, tema: (i + j) % 2 ? 'oscuro' : 'claro', idioma: ['es', 'en', 'pseudo'][(i + j) % 3] })))
for (const pantalla of [...SECCIONES, 'ignorados', 'informe']) { caso(pantalla, { contraste: true }); caso(pantalla, { idioma: 'pseudo', ancho: 900, alto: 600 }); caso(pantalla, { ancho: 960, alto: 600, escala: 2 }) }
for (const [ancho, alto] of [[900, 600], [1440, 900]]) caso('desconexion', { ancho, alto, escena: '' })
for (const datos of ['nombres', 'vacio']) for (const pantalla of ['objetivo', 'buscar']) caso(pantalla, { datos, ancho: 1280, alto: 800 })
// 150 % y 200 %: la escala del sistema reduce el espacio disponible en píxeles CSS.
for (const pantalla of ['mapa', 'lista', 'ficha']) {
  caso(pantalla, { ancho: 1280, alto: 720, escala: 1.5 })
  caso(pantalla, { ancho: 960, alto: 600, escala: 2 })
}

// 150 % y 200 % en todas las demás pantallas, y el texto al doble en ventanas de 1280×800 y de 900×600.
const TODAS = Object.keys(PANTALLAS)
const SIN = ['eleccion', 'leyendo', 'pausada', 'parcial', 'problemas', 'desconexion']
TODAS.forEach((pantalla, i) => {
  const o = { ...(SIN.includes(pantalla) ? { escena: pantalla === 'leyendo' ? 'quieta' : '' } : {}), idioma: ['es', 'en', 'pseudo'][i % 3] }
  const tema = i % 2 ? 'oscuro' : 'claro'
  caso(pantalla, { ...o, tema, ancho: 1280, alto: 720, escala: 1.5 })
  caso(pantalla, { ...o, tema: i % 2 ? 'claro' : 'oscuro', ancho: 960, alto: 600, escala: 2 })
  caso(pantalla, { ...o, tema, ancho: 640, alto: 400, escala: 2 })
  caso(pantalla, { ...o, tema, ancho: 450, alto: 300, escala: 2 })
})
for (const [ancho, alto] of [[900, 600], [1440, 900]]) for (const idioma of ['es', 'en', 'pseudo']) caso('ajustes', { ancho, alto, idioma, tema: idioma === 'en' ? 'oscuro' : 'claro' })
caso('ajustes', { contraste: true })
VENTANAS.forEach(([ancho, alto], i) => ['actualizacion', 'novedades', 'descargando', 'firma', 'version'].forEach((pantalla, j) =>
  caso(pantalla, { ancho, alto, tema: (i + j) % 2 ? 'oscuro' : 'claro', idioma: ['es', 'en', 'pseudo'][(i + j) % 3] })))
for (const pantalla of ['actualizacion', 'novedades', 'version']) {
  caso(pantalla, { contraste: true })
  caso(pantalla, { ancho: 900, alto: 600, idioma: 'pseudo' })
  caso(pantalla, { ancho: 640, alto: 400, escala: 2, idioma: 'es' })
  caso(pantalla, { ancho: 450, alto: 300, escala: 2, idioma: 'en', tema: 'oscuro' })
}

const [parte, partes] = (process.env.PARTE ?? '1/1').split('/').map(Number)
const s = await servir()
const nav = await navegador()
const vistos = new Set()
const pendientes = casos.map((c) => ({ ...c, nombre: [c.pantalla, c.datos, `${c.ancho ?? 1440}x${c.alto ?? 900}`, c.escala && `@${c.escala}`, c.contraste ? 'contraste' : (c.tema ?? 'claro'), c.idioma].filter(Boolean).join('_') })).filter((c) => !vistos.has(c.nombre) && vistos.add(c.nombre)).filter((c) => new RegExp(filtro).test(c.nombre)).filter((_, i) => i % partes === parte - 1)
let errores = 0
const total = pendientes.length
async function obrero() {
  for (let c; (c = pendientes.shift()); ) {
    let p
    try {
      p = await pagina(nav, s.url, { ...c, vista: c.pantalla === 'lista' ? 'lista' : 'mapa', leyenda: c.pantalla === 'leyenda', percance: PERCANCE[c.pantalla] })
      await PANTALLAS[c.pantalla](p)
      await pausa(p)
      await p.screenshot({ path: `${destino}/${c.nombre}.png` })
      const desborde = await p.evaluate(() => document.documentElement.scrollWidth > innerWidth || (document.documentElement.scrollHeight > innerHeight && !matchMedia('(max-width: 760px), (max-height: 460px)').matches))
      if (p.fallos.length || desborde) { errores++; console.error(c.nombre, desborde ? 'DESBORDA' : '', p.fallos) }
    } catch (e) { errores++; console.error(c.nombre, String(e).split('\n')[0]) }
    await p?.context().close()
  }
}
await Promise.all(Array.from({ length: 6 }, obrero))
await nav.close()
s.cerrar()
console.log(`${total} capturas, ${errores} con errores`)
process.exit(errores ? 1 : 0)
