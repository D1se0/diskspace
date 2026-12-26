// Conduce la app de Windows desde fuera con las mismas órdenes que WebDriver.
import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'
import { chromium } from 'playwright-core'

const orden = fileURLToPath(new URL('../../../scripts/win.sh', import.meta.url))
/** Ejecuta PowerShell en el cliente de pruebas y devuelve sus líneas. */
export const ps = (texto) => execFileSync(orden, { input: texto, encoding: 'utf8', stdio: ['pipe', 'pipe', 'ignore'], maxBuffer: 1 << 26 }).split(/\r?\n/).filter((l) => l && !l.startsWith('#< CLIXML') && !l.startsWith('<Objs'))

export async function conducir(cdp) {
  const navegador = await chromium.connectOverCDP(cdp)
  const pagina = navegador.contexts()[0].pages()[0]
  const elementos = new Map()
  const W3C = 'element-6066-11e4-a52e-4f735466cecf'
  const ordenes = {
    '/execute/sync': ({ script, args }) => pagina.evaluate(`(function(){${script}\n}).apply(null, ${JSON.stringify(args)})`),
    '/execute/async': ({ script, args }) => pagina.evaluate(`new Promise((fin) => (function(){${script}\n}).apply(null, [...${JSON.stringify(args)}, fin]))`),
    '/element': async ({ value }) => {
      const e = await pagina.$(`xpath=${value}`)
      if (!e) throw new Error(`no está: ${value}`)
      const id = String(elementos.size); elementos.set(id, e)
      return { [W3C]: id }
    },
    '/screenshot': async () => (await pagina.screenshot()).toString('base64'),
    '/actions': async ({ actions: [{ actions }] }) => {
      for (const a of actions) {
        if (a.type === 'pointerMove') await elementos.get(a.origin[W3C]).hover()
        else if (a.type === 'pointerDown') await pagina.mouse.down()
        else if (a.type === 'pointerUp') await pagina.mouse.up()
        else await new Promise((ok) => setTimeout(ok, a.duration))
      }
    },
    '': () => navegador.close(),
  }
  return {
    pide: (_, ruta, cuerpo) => {
      const e = /^\/element\/(\d+)\/click$/.exec(ruta)
      return e ? elementos.get(e[1]).click({ timeout: 5000 }) : ordenes[ruta](cuerpo)
    },
    huella: () => ps(String.raw`Get-ChildItem V:\Users\ana -Recurse -File -Force | Where-Object FullName -notlike '*\app.diskspace.desktop\*' | ForEach-Object { "$($_.FullName) $($_.Length) $($_.LastWriteTimeUtc.Ticks)" }`),
    nacio: () => Number(ps('([DateTimeOffset](Get-Process diskspace-desktop).StartTime).ToUnixTimeMilliseconds()')[0]),
    // El informe va a la carpeta de descargas del sistema: se comprueba y se retira.
    informe: async () => {
      const f = /Guardado en\s+(.+?\.html)/.exec(await pagina.evaluate('document.querySelector("main").innerText'))?.[1]
      const [tamano] = ps(`(Get-Item -LiteralPath '${f}').Length; Remove-Item -LiteralPath '${f}'`)
      assert.ok(Number(tamano) > 1000, `${f}: ${tamano}`)
      return f
    },
  }
}
