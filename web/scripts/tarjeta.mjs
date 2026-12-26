// La imagen que se ve al compartir la web.
import { abrir, servir } from '../pruebas/util.mjs'
const s = await servir()
const nav = await abrir()
const p = await nav.newPage({ viewport: { width: 1200, height: 630 }, reducedMotion: 'reduce' })
await p.goto(s.url)
await p.waitForFunction(() => window.lista)
await p.addStyleTag({ content: '.cabecera, .sonda, .botones, .baja { display: none !important } .nombre { margin-top: 0 !important }' })
await p.evaluate(() => document.fonts.ready)
await p.evaluate(() => dispatchEvent(new Event('resize')))
await p.waitForTimeout(500)
await p.screenshot({ path: new URL('../public/tarjeta.png', import.meta.url).pathname })
await nav.close()
s.cerrar()
