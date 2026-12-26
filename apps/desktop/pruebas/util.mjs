import { chromium } from 'playwright-core'
import { createServer } from 'node:http'
import { readFile } from 'node:fs/promises'
import { extname, join, normalize } from 'node:path'

const DIST = new URL('../dist/', import.meta.url).pathname
const TIPOS = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.woff2': 'font/woff2' }

export async function servir() {
  const s = createServer(async (q, r) => {
    const ruta = normalize(new URL(q.url, 'http://x').pathname)
    try {
      const f = join(DIST, ruta === '/' ? 'index.html' : ruta)
      r.setHeader('content-type', TIPOS[extname(f)] ?? 'application/octet-stream')
      r.end(await readFile(f))
    } catch {
      r.statusCode = ruta === '/favicon.ico' ? 204 : 404
      r.end()
    }
  })
  await new Promise((ok) => s.listen(0, '127.0.0.1', ok))
  return { url: `http://127.0.0.1:${s.address().port}/`, cerrar: () => s.close() }
}

export const navegador = () => chromium.launch({ executablePath: process.env.CHROMIUM ?? '/usr/bin/chromium', args: ['--no-sandbox', '--force-color-profile=srgb'] })

/** Abre la app en un estado conocido. */
export async function pagina(nav, url, o = {}) {
  const { ancho = 1440, alto = 900, escala = 1, tema = 'claro', idioma = 'es', datos = 'normal', vista = 'mapa', leyenda = false, reducido = true, contraste = false, escena = null, percance = null } = o
  const ctx = await nav.newContext({ viewport: { width: ancho, height: alto }, deviceScaleFactor: escala, reducedMotion: reducido ? 'reduce' : 'no-preference', forcedColors: contraste ? 'active' : 'none' })
  await ctx.addInitScript((p) => {
    if (sessionStorage.getItem('puesto')) return
    sessionStorage.setItem('puesto', '1')
    for (const [k, v] of Object.entries(p)) localStorage.setItem(k, v)
  }, { tema, idioma, vista, ...(leyenda ? {} : { 'leyenda-vista': '1' }) })
  const p = await ctx.newPage()
  p.setDefaultTimeout(9000)
  p.fallos = []
  p.on('console', (m) => m.type() === 'error' && p.fallos.push(m.text()))
  p.on('pageerror', (e) => p.fallos.push(String(e)))
  await p.goto(`${url}?datos=${datos}${escena === null ? '' : `&escena=${escena}`}${percance ? `&percance=${percance}` : ''}`)
  await p.waitForSelector('.titular, .eleccion li')
  await p.evaluate(() => document.fonts.ready)
  await p.waitForTimeout(150)
  return p
}
export const capa = (p, texto) => p.locator(`.capa[aria-label^="${texto}"]`).first()
