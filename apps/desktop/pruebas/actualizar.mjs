// Actualiza la app instalada contra un servidor local. Lo lanza scripts/probar-paquetes.sh.
// Uso: actualizar.mjs <ejecutable> <caso> <carpeta con la versión nueva> <salida>
import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { createReadStream, readFileSync, statSync } from 'node:fs'
import { createServer } from 'node:https'
import { basename, join } from 'node:path'

const [, , binario, caso, nueva, salida] = process.argv
const pedidos = []
const servidor = createServer({ key: readFileSync('/tls/clave.pem'), cert: readFileSync('/tls/cert.pem') }, (q, r) => {
  pedidos.push(`${q.method} ${q.url} ${JSON.stringify(q.headers)}`)
  const f = join(nueva, basename(decodeURIComponent(q.url)))
  if (caso === 'manipulada' && !f.endsWith('.json')) {
    const b = readFileSync(f); b[b.length >> 1] ^= 1
    r.setHeader('content-length', b.length); return r.end(b)
  }
  try { r.setHeader('content-length', statSync(f).size); createReadStream(f).pipe(r) } catch { r.statusCode = 404; r.end() }
})
if (caso !== 'sin-red') await new Promise((ok) => servidor.listen(443, '127.0.0.1', ok))

const espera = (ms) => new Promise((ok) => setTimeout(ok, ms))
let base
async function pide(metodo, ruta, cuerpo) {
  const r = await fetch(base + ruta, { signal: AbortSignal.timeout(30_000), method: metodo, ...(cuerpo === undefined ? {} : { headers: { 'content-type': 'application/json' }, body: JSON.stringify(cuerpo) }) })
  const { value } = await r.json()
  if (!r.ok) throw new Error(`${ruta}: ${value.error} ${value.message}`)
  return value
}
const js = (script, ...args) => pide('POST', '/execute/sync', { script, args })
async function hasta(que, f, ms = 60_000) {
  for (const fin = Date.now() + ms; Date.now() < fin; await espera(100)) { const v = await f().catch(() => null); if (v) return v }
  throw new Error(`no llegó: ${que}; se ve: ${await js('return document.body.innerText').catch(() => '(nada)')}`)
}
async function abrir(prepara) {
  base = 'http://127.0.0.1:4444'
  const s = await pide('POST', '/session', { capabilities: { alwaysMatch: { 'webkitgtk:browserOptions': { binary: binario } } } })
  base += `/session/${s.sessionId}`
  await hasta('la app', () => js('return !!document.querySelector(".eleccion li")'))
  if (prepara) { await js(`localStorage.clear(); localStorage.setItem("idioma", "es"); ${prepara}; location.reload()`); await espera(500); await hasta('la app', () => js('return !!document.querySelector(".eleccion li")')) }
}
// De la pantalla virtual: la captura del controlador se cuelga en WebKitGTK 2.50 sin tarjeta gráfica.
const foto = async (n) => execFileSync('import', ['-window', 'root', join(salida, `${n}.png`)])
const ajustes = async () => { await js('document.querySelector(".ajustes .abre").click()'); return js('return document.querySelector("#ajustes").innerText') }
const cuerpo = () => js('return document.body.innerText')

if (caso === 'version') {
  await abrir('0')
  const t = await ajustes()
  assert.ok(t.includes(`Diskspace ${nueva}`), t)
} else if (caso === 'apagada') {
  await abrir('localStorage.setItem("actualizar", "no")')
  pedidos.length = 0
  await pide('DELETE', '')
  await espera(1500)
  // Al volver a abrir, la elección se conserva y no sale ninguna petición.
  await abrir()
  await espera(3000)
  assert.doesNotMatch(await cuerpo(), /Ya puedes instalar/)
  assert.deepEqual(pedidos, [])
} else if (caso === 'sin-red') {
  await abrir('0')
  await espera(2500)
  assert.doesNotMatch(await cuerpo(), /Ya puedes instalar|No he podido/, 'sin red no molesta')
  await ajustes(); await js('document.querySelector(".version .enlace").click()')
  await hasta('la explicación', async () => /Sigues con la que tienes/.test(await cuerpo()))
} else {
  await abrir('0')
  await hasta('el aviso', async () => /Ya puedes instalar Diskspace 0\.1\.1/.test(await cuerpo()))
  assert.ok(!/ana|home|0\.1\.0/.test(pedidos.join('\n')), `la petición no dice quién eres ni qué tienes: ${pedidos}`)
  await foto(`aviso-${caso}`)
  await js('[...document.querySelectorAll("button")].find((b) => b.innerText === "Instalar y reiniciar").click()')
  if (caso === 'manipulada') {
    await hasta('el rechazo', async () => /no lleva la firma de Diskspace/.test(await cuerpo()))
    await foto('firma')
  } else {
    // Al reiniciarse, la ventana que se controlaba desaparece.
    for (let i = 0; ; i++) {
      const t = await js('return document.body.innerText').catch(() => null)
      if (t === null) break
      if (/No he podido|no lleva la firma|Hay un trabajo/.test(t) || i > 400) throw new Error(t)
      await espera(150)
    }
  }
}
if (caso !== 'actualiza') await pide('DELETE', '').catch(() => {})
console.log(`ok    ${caso}`)
process.exit(0)
