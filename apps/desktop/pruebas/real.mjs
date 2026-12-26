// Recorridos sobre la app compilada. En Linux, por WebDriver, con scripts/recorridos-reales.sh.
// En Windows, por el puerto de depuración de WebView2, con scripts/recorridos-windows.sh.
import assert from 'node:assert/strict'
import { lstatSync, readdirSync, readFileSync, readlinkSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'

import { conducir } from './webview2.mjs'

const [, , binario, salida] = process.argv
const win = binario === 'windows' ? await conducir(process.env.CDP) : null
const CASA = process.env.HOME
const W3C = 'element-6066-11e4-a52e-4f735466cecf'
let base = 'http://127.0.0.1:4444'
async function pide(metodo, ruta, cuerpo) {
  if (win) return win.pide(metodo, ruta, cuerpo)
  const r = await fetch(base + ruta, { method: metodo, ...(cuerpo === undefined ? {} : { headers: { 'content-type': 'application/json' }, body: JSON.stringify(cuerpo) }) })
  const { value } = await r.json()
  if (!r.ok) throw new Error(`${ruta}: ${value.error} ${value.message}`)
  return value
}
const espera = (ms) => new Promise((ok) => setTimeout(ok, ms))
const js = (codigo, ...args) => pide('POST', '/execute/sync', { script: codigo, args })
const luego = (codigo, ...args) => pide('POST', '/execute/async', { script: codigo, args })
const busca = (xpath) => pide('POST', '/element', { using: 'xpath', value: xpath }).then((e) => e[W3C])
async function hasta(que, f, ms = 8_000) {
  const fin = Date.now() + ms
  for (;;) {
    const v = await f().catch(() => null)
    if (v) return v
    if (Date.now() > fin) throw new Error(`no llegó: ${que}`)
    await espera(60)
  }
}
const pulsa = async (xpath) => pide('POST', `/element/${await hasta(xpath, () => busca(xpath))}/click`, {})
const boton = (texto) => pulsa(`//button[normalize-space(.)="${texto}"][not(@disabled)]`)
const seccion = (s) => pulsa(`//button[@data-seccion="${s}"][not(@disabled)]`)
const texto = (s = 'main') => js('return document.querySelector(arguments[0])?.innerText ?? ""', s)
const foto = async (n) => writeFileSync(join(salida, `${n}.png`), Buffer.from(await pide('GET', '/screenshot'), 'base64'))

/** Nombre, tamaño y fecha de todo lo que hay, menos lo que escribe la propia app. */
function huella() {
  if (win) return win.huella()
  const h = []
  const anda = (d) => {
    for (const n of readdirSync(d).sort()) {
      const r = join(d, n), m = lstatSync(r)
      if (/app\.diskspace|\/\.cache\/(mesa|fontconfig|diskspace)|\/\.dbus|\/\.local\/share\/Trash\/(info|files)$/.test(r) && !/viejo/.test(r)) { if (r.endsWith('files')) anda(r); continue }
      if (m.isDirectory()) anda(r)
      else h.push(`${r} ${m.size} ${m.mtimeMs}`)
    }
  }
  anda(CASA)
  return h
}

/** Qué falta y qué sobra respecto al principio. */
const cambios = () => { const ya = huella(); return [...antes.filter((x) => !ya.includes(x)).map((x) => `falta ${x}`), ...ya.filter((x) => !antes.includes(x)).map((x) => `sobra ${x}`)] }

/** Límites de velocidad: en un equipo compartido (CI) solo avisan, porque miden la máquina y no la app. */
const rapido = (ok, m) => { if (ok) return; if (!process.env.CI) assert.fail(m); console.log(`::warning::Más lento de lo previsto: ${m}`) }
let mal = 0
async function prueba(nombre, f) {
  const t = performance.now()
  try {
    const nota = await f()
    console.log(`ok    ${nombre}${nota ? ` — ${nota}` : ''} (${Math.round(performance.now() - t)} ms)`)
  } catch (e) {
    mal++
    console.log(`FALLA ${nombre}\n      ${e.message}`)
    await foto(`falla-${mal}`).catch(() => {})
  }
}

/** Milisegundos, desde que nació el proceso, hasta un instante de la página. */
function desdeNacer(instante) {
  const pid = readdirSync('/proc').find((d) => { try { return /^\d+$/.test(d) && readlinkSync(`/proc/${d}/exe`) === binario } catch { return false } })
  const nacio = Number(readFileSync(`/proc/${pid}/stat`, 'utf8').split(') ')[1].split(' ')[19]) * 10
  const encendido = Date.now() - Number(readFileSync('/proc/uptime', 'utf8').split(' ')[0]) * 1000
  return Math.round(instante - encendido - nacio)
}

if (!win) {
  const sesion = await pide('POST', '/session', { capabilities: { alwaysMatch: { 'webkitgtk:browserOptions': { binary: binario } } } })
  base += `/session/${sesion.sessionId}`
  await pide('POST', '/timeouts', { script: 20_000 })
  await pide('POST', '/window/rect', { width: 1280, height: 800 })
}

await prueba('arranque', async () => {
  await hasta('la elección', () => js('return document.querySelectorAll(".eleccion li").length'))
  // En Windows se llega tarde a mirar: la página recuerda cuándo pintó la elección.
  const listo = win ? await luego('new PerformanceObserver((l) => arguments[0](performance.timeOrigin + l.getEntries().at(-1).startTime)).observe({ type: "largest-contentful-paint", buffered: true })') : Date.now()
  await js('localStorage.setItem("idioma","es"); localStorage.setItem("leyenda-vista","1"); location.reload()')
  await hasta('la elección', () => js('return document.querySelectorAll(".eleccion li").length && document.documentElement.lang === "es"'))
  const ms = win ? Math.round(listo - win.nacio()) : desdeNacer(listo)
  assert.ok(ms > 0, `${ms} ms`)
  rapido(ms < 2000, `arranque en ${ms} ms`)
  return `${ms} ms desde que nace el proceso hasta poder elegir`
})
const antes = huella()
await prueba('analizar la carpeta personal', async () => {
  await pulsa('//li//button[contains(.,"Tu carpeta personal")]')
  await hasta('el resultado', () => js('return !!document.querySelector(".desglose")'))
  assert.match(await texto('.titular'), /Puedes recuperar/)
  await espera(500); await foto('mapa')
  await seccion('disco')
})
await prueba(`fluidez en ${win ? 'WebView2' : 'WebKitGTK'}`, async () => {
  const mide = (accion) => luego(`const [a, fin] = arguments, t = []; let sigue = true
    const cuadro = (x) => { t.push(x); sigue && requestAnimationFrame(cuadro) }; requestAnimationFrame(cuadro)
    setTimeout(() => {
      const c = [...document.querySelectorAll('.capa')].find((e) => /Dependencias de 3/.test(e.ariaLabel ?? e.getAttribute('aria-label')))
      if (a === 'abrir') c.dispatchEvent(new MouseEvent('dblclick', { bubbles: true }))
      else dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }))
    }, 60)
    setTimeout(() => { sigue = false; if (!!document.querySelector('.titular.abierto') !== (a === 'abrir')) return fin(['no respondió']); const d = t.slice(1).map((x, i) => x - t[i]).sort((x, y) => x - y); fin([d.length, d[Math.floor(d.length * .5)], d.at(-1)]) }, 700)`, accion)
  const r = [], peores = []
  for (const a of ['abrir', 'volver', 'abrir', 'volver']) { const [n, m, p] = await mide(a); assert.equal(typeof n, 'number', n); peores.push(p); r.push(`${a} ${n} fotogramas, mediana ${m.toFixed(0)}, peor ${p.toFixed(0)} ms`) }
  rapido(Math.max(...peores) < 100, r.join('; '))
  return r.join('; ')
})
await prueba('abrir una capa enseña sus partes con nombre', async () => {
  await js(`[...document.querySelectorAll('.capa')].find((e) => /Dependencias de 3/.test(e.getAttribute('aria-label'))).dispatchEvent(new MouseEvent('dblclick', { bubbles: true }))`)
  await espera(900); await foto('abierta')
  assert.match(await texto('.capas'), /tienda/)
  await boton('Volver'); await espera(600)
})
await prueba('texto al 200 %', async () => {
  const ancho = await js('return innerWidth')
  await boton('Ajustes')
  await js('const s = [...document.querySelectorAll("#ajustes select")].at(-1); s.value = "200"; s.dispatchEvent(new Event("change", { bubbles: true }))')
  await hasta('la ampliación', () => js('return innerWidth < arguments[0] * 0.6', ancho))
  await espera(400)
  const r = await js('const c = document.querySelector("canvas"), b = c.getBoundingClientRect(); return [document.documentElement.scrollWidth - innerWidth, c.width / b.width]')
  await foto('texto-200')
  assert.ok(r[0] <= 0, `desborda ${r[0]} px`); assert.ok(r[1] >= 1.9, `lienzo borroso: ${r[1]}`)
  await js('const s = [...document.querySelectorAll("#ajustes select")].at(-1); s.value = "100"; s.dispatchEvent(new Event("change", { bubbles: true }))')
  await hasta('el tamaño normal', () => js('return innerWidth === arguments[0]', ancho))
  await boton('Ajustes')
})
await prueba('necesito una cantidad, revisar, mover y deshacer', async () => {
  await seccion('objetivo'); await pulsa('//div[contains(@class,"habituales")]/button[1]')
  await hasta('la propuesta', async () => /solo llego|Reúno/.test(await texto()))
  await boton('Revisar antes de mover'); await hasta('el plan', () => js('return !!document.querySelector(".revision")'))
  await foto('plan'); await boton('Mover a la papelera')
  await hasta('el resultado', async () => /Movido a la papelera/.test(await texto()))
  assert.notDeepEqual(cambios(), [], 'se ha movido algo'); await espera(1000); await foto('movido')
  await boton('Deshacer'); await hasta('la vuelta', async () => /Todo ha vuelto a su sitio/.test(await texto('body')))
  assert.deepEqual(cambios(), [], 'la carpeta queda idéntica')
})
await prueba('buscar', async () => {
  await seccion('buscar')
  await js('const c = document.querySelector("search input"); c.value = "boda"; c.dispatchEvent(new Event("input", { bubbles: true }))')
  await hasta('los resultados', async () => /2 resultados/.test(await texto()))
  assert.match(await texto(), /boda \(1\)\.jpg/)
})
await prueba('duplicados: retirar uno y deshacer', async () => {
  await seccion('copias'); await boton('Buscar duplicados')
  await hasta('los grupos', async () => /Dejando una copia/.test(await texto())); await boton('Marcar las que sobran')
  await boton('Revisar antes de mover'); await boton('Mover a la papelera')
  await hasta('el resultado', async () => /Movido a la papelera/.test(await texto()))
  assert.doesNotMatch(await texto('body'), /Todo ha vuelto/, 'el aviso anterior ya no está: el nuevo se anunciará')
  await espera(1000); await boton('Deshacer'); await hasta('la vuelta', async () => /Todo ha vuelto a su sitio/.test(await texto('body')))
  assert.deepEqual(cambios(), [], 'la carpeta queda idéntica')
})
await prueba('proyectos, qué ha crecido, historial, ignorados e informe', async () => {
  for (const [s, r] of [['proyectos', /tienda[\s\S]*node_modules/], ['crecido', /Aún no hay con qué comparar/], ['historial', /Restaurado/], ['ignorados', /No has ignorado nada/]]) {
    await seccion(s); await hasta(s, async () => { await js('document.querySelectorAll("main details").forEach((d) => (d.open = true))'); return r.test(await texto()) })
  }
  await seccion('informe'); await boton('Guardar informe'); await hasta('el informe', async () => /Guardado en/.test(await texto()))
  if (win) return win.informe()
  assert.ok(readdirSync(join(CASA, 'Descargas')).some((n) => /^diskspace-informe.*\.html$/.test(n)))
})
await prueba('quitar un bloqueo, retirar y deshacer', async () => {
  const previo = huella()
  await seccion('buscar')
  await js('const c = document.querySelector("search input"); c.value = "zreciente"; c.dispatchEvent(new Event("input", { bubbles: true }))')
  await hasta('el resultado', async () => /1 resultado/.test(await texto()))
  await pulsa('//div[starts-with(@id,"fila-")]//span[contains(@class,"nombre")]/button')
  await hasta('la ficha', async () => /En uso/.test(await texto('.ficha')))
  await boton('Quitar el bloqueo…'); await hasta('el riesgo', async () => /Has trabajado hace poco en este proyecto/.test(await texto('.ficha'))); await foto('bloqueo')
  await boton('Quitar el bloqueo'); await boton('Añadir a la bandeja')
  await pulsa('//section[contains(@class,"ficha")]//button[normalize-space(.)="Revisar antes de mover"]')
  await hasta('el plan', async () => /Has quitado su bloqueo/.test(await texto()))
  await boton('Mover a la papelera'); await hasta('el resultado', async () => /Movido a la papelera/.test(await texto()))
  assert.ok(previo.some((x) => /zreciente/.test(x) && !huella().includes(x)), 'se ha movido')
  await espera(1000); await boton('Deshacer'); await hasta('la vuelta', async () => /Todo ha vuelto a su sitio/.test(await texto('body')))
  assert.deepEqual(huella().toSorted(), previo.toSorted(), 'la carpeta queda idéntica')
})
await prueba('borrar para siempre exige mantener pulsado', async () => {
  await seccion('disco'); await boton('Revisar la propuesta'); await pulsa('//summary[normalize-space(.)="Borrar para siempre"]')
  const b = await hasta('el botón', () => busca('//button[contains(@class,"mantener")]'))
  const raton = (pausa) => pide('POST', '/actions', { actions: [{ type: 'pointer', id: 'r', parameters: { pointerType: 'mouse' }, actions: [{ type: 'pointerMove', duration: 0, x: 0, y: 0, origin: { [W3C]: b } }, { type: 'pointerDown', button: 0 }, { type: 'pause', duration: pausa }, { type: 'pointerUp', button: 0 }] }] })
  await raton(300); await espera(400); assert.equal(await js('return !!document.querySelector(".revision")'), true, 'una pulsación corta no borra')
  await raton(1900); await hasta('el resultado', async () => /Borrado para siempre/.test(await texto()))
  await espera(1000); await foto('borrado')
})
await prueba('borrar para siempre dos archivos propios, solo tras desbloquearlo', async () => {
  const previo = huella()
  await seccion('buscar')
  await js('const c = document.querySelector("search input"); c.value = "boda"; c.dispatchEvent(new Event("input", { bubbles: true }))')
  await hasta('los resultados', async () => /2 resultados/.test(await texto()))
  await js('document.querySelectorAll(".lista .marca input").forEach((e) => e.click())')
  await boton('Revisar antes de mover'); await hasta('el plan', () => js('return !!document.querySelector(".revision")'))
  await js('document.querySelector(".siempre").open = true')
  assert.match(await texto(), /2 elementos son contenido tuyo[\s\S]*No hay vuelta atrás/)
  assert.equal(await js('return !!document.querySelector(".mantener")'), false, 'cerrado hasta desbloquearlo')
  await pulsa('//div[contains(@class,"mio")]//input'); await espera(300); await foto('desbloqueado')
  const b = await hasta('el botón', () => busca('//button[contains(@class,"mantener")]'))
  await pide('POST', '/actions', { actions: [{ type: 'pointer', id: 'r', parameters: { pointerType: 'mouse' }, actions: [{ type: 'pointerMove', duration: 0, x: 0, y: 0, origin: { [W3C]: b } }, { type: 'pointerDown', button: 0 }, { type: 'pause', duration: 1900 }, { type: 'pointerUp', button: 0 }] }] })
  await hasta('el resultado', async () => /Borrado para siempre/.test(await texto()))
  const ya = huella(), faltan = previo.filter((x) => !ya.includes(x))
  assert.equal(faltan.length, 2, faltan.join('; ')); assert.ok(faltan.every((x) => /boda/.test(x)))
  assert.deepEqual(ya.filter((x) => !previo.includes(x)), [], 'no aparece nada nuevo')
})
await pide('DELETE', '').catch(() => {})
process.exit(mal ? 1 : 0)
