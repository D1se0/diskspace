// Fotografía la copia de la app que lleva la web, sección a sección.
import { execFileSync } from 'node:child_process'
import { mkdtempSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { abrir, servir } from '../pruebas/util.mjs'

const s = await servir(new URL('../public/', import.meta.url).pathname, '/')
const nav = await abrir()
const p = await nav.newPage({ viewport: { width: 1440, height: 900 }, reducedMotion: 'reduce' })
await p.addInitScript(() => { localStorage.setItem('leyenda-vista', '1'); localStorage.setItem('tema', 'claro'); localStorage.setItem('idioma', 'es') })
const dir = mkdtempSync(join(tmpdir(), 'capturas-'))
for (const seccion of ['disco', 'objetivo', 'buscar', 'copias', 'proyectos', 'crecido', 'historial', 'ignorados', 'informe']) {
  await p.goto(`${s.url}app/index.html?datos=normal`)
  await p.waitForSelector('[data-seccion]')
  await p.evaluate(() => document.fonts.ready)
  if (seccion === 'ignorados') { await p.locator('.capa').nth(4).click(); await p.locator('.ficha footer .enlace').click(); await p.keyboard.press('Escape') }
  await p.locator(`[data-seccion=${seccion}]`).click()
  if (seccion === 'buscar') await p.locator('search input').first().fill('tamaño:>100MB')
  if (seccion === 'copias') { await p.locator('.pedir .boton').click(); await p.locator('.hoja header .enlace').first().click() }
  await p.waitForTimeout(700)
  const f = join(dir, `${seccion}.png`)
  await p.screenshot({ path: f })
  execFileSync('convert', [f, '-quality', '82', '-define', 'webp:method=6', new URL(`../public/capturas/${seccion}.webp`, import.meta.url).pathname])
}
rmSync(dir, { recursive: true })
await nav.close()
s.cerrar()
