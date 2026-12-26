// Fotografía cada escena con el movimiento activado. Uso: node pruebas/capturas.mjs <carpeta> [ancho] [alto] [filtro]
import { mkdirSync } from 'node:fs'
import { abrir, servir } from './util.mjs'

const [destino = 'capturas', ancho = '1440', alto = '900', filtro = ''] = process.argv.slice(2)
mkdirSync(destino, { recursive: true })
const s = await servir()
const nav = await abrir()
const movil = Number(ancho) < 760
const ctx = await nav.newContext({ viewport: { width: Number(ancho), height: Number(alto) }, hasTouch: movil, isMobile: movil })
const p = await ctx.newPage()
p.on('console', (m) => ['error', 'warning'].includes(m.type()) && console.log('consola:', m.text().slice(0, 300)))
p.on('pageerror', (e) => console.log('error:', String(e).slice(0, 300)))
const foto = (n) => p.screenshot({ path: `${destino}/${n}_${ancho}.png` })
const PAGINAS = { portada: ['', ['inicio', 'columna', 'veredictos', 'mapa', 'ficha', 'tamiz', 'reunir', 'luz', 'terminal', 'app', 'millon', 'futuro', 'fondo']], manual: ['manual/', ['contenido', 'instalar', 'veredictos', 'busqueda', 'terminal', 'motor', 'problemas']], reglas: ['reglas/', ['contenido', 'anatomia']], ruta: ['hoja-de-ruta/', ['contenido', 'hecho', 'cambios', 'pendiente']] }
for (const [nombre, [dir, ids]] of Object.entries(PAGINAS)) {
  if (filtro && !nombre.includes(filtro) && !ids.includes(filtro)) continue
  await p.goto(s.url + dir)
  await p.evaluate(() => document.fonts.ready)
  await p.waitForTimeout(2600)
  for (const id of ids) {
    if (filtro && filtro !== nombre && filtro !== id) continue
    await p.evaluate((i) => { document.documentElement.style.scrollBehavior = 'auto'; const e = document.getElementById(i); const b = e.getBoundingClientRect(); scrollTo(0, i === 'contenido' || i === 'inicio' ? 0 : scrollY + b.top + (e.classList.contains('fijo') ? Math.max(0, b.height - innerHeight) * 0.5 : 0)) }, id)
    await p.waitForTimeout(2300)
    await foto(`${nombre}-${id}`)
  }
}
await nav.close()
s.cerrar()
