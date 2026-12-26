// Crea las imágenes del README en docs/readme/: cabecera, demostración y capturas.
// Uso: npm run app && npm run build && node scripts/imagenes-readme.mjs [cabecera|demo|capturas]
import { execFileSync } from 'node:child_process'
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { abrir, servir } from '../pruebas/util.mjs'

const que = process.argv[2]
const sale = (f) => new URL(`../../docs/readme/${f}`, import.meta.url).pathname
const dir = mkdtempSync(join(tmpdir(), 'readme-'))
const nav = await abrir()
const app = await servir(new URL('../public/', import.meta.url).pathname, '/')
const web = await servir()

async function abrirApp(tema, ancho = 1440, alto = 900, movimiento = 'reduce') {
  const p = await nav.newPage({ viewport: { width: ancho, height: alto }, reducedMotion: movimiento })
  await p.addInitScript((t) => { localStorage.setItem('leyenda-vista', '1'); localStorage.setItem('tema', t); localStorage.setItem('idioma', 'es') }, tema)
  await p.goto(`${app.url}app/index.html?datos=normal`)
  await p.waitForSelector('.capa')
  await p.evaluate(() => document.fonts.ready)
  await p.waitForTimeout(700)
  return p
}
const webp = (png, f) => execFileSync('convert', [png, '-quality', '86', '-define', 'webp:method=6', sale(f)])

if (!que || que === 'capturas') {
  for (const tema of ['claro', 'oscuro']) {
    const p = await abrirApp(tema)
    const toma = async (n) => { await p.waitForTimeout(700); const f = join(dir, `${n}-${tema}.png`); await p.screenshot({ path: f }); webp(f, `${n}-${tema}.webp`) }
    await toma('mapa')
    await p.locator('.capa').nth(4).click(); await toma('ficha')
    await p.keyboard.press('Escape')
    await p.locator('[data-seccion=objetivo]').click(); await toma('reunir')
    await p.locator('[data-seccion=copias]').click(); await p.locator('.pedir .boton').click(); await p.locator('.hoja header .enlace').first().click(); await toma('duplicados')
    await p.close()
  }
}
if (!que || que === 'cabecera') {
  for (const tema of ['claro', 'oscuro']) {
    const p = await nav.newPage({ viewport: { width: 1600, height: 760 }, reducedMotion: 'reduce', colorScheme: tema === 'claro' ? 'light' : 'dark', deviceScaleFactor: 1.5 })
    await p.goto(web.url)
    await p.waitForFunction(() => window.lista)
    const img = readFileSync(sale(`mapa-${tema}.webp`)).toString('base64')
    await p.addStyleTag({ content: `.cabecera,.sonda,.botones,.baja,.nombre ~ *,main > *:not(:first-child),footer{display:none!important}${tema === 'oscuro' ? '.luz{--fondo:#10181a!important;--tinta:#e8eeec!important;--tenue:#a9b8b4!important}' : ''}.nombre{margin-top:0!important}
      #lema{position:fixed;z-index:9;left:420px;top:400px;width:300px;color:${tema === 'oscuro' ? '#e8eeec' : '#14201e'};font:650 31px/1.2 'Archivo Variable',sans-serif}#lema small{display:block;margin-top:22px;font:500 19px/1.45 'Atkinson Hyperlegible Next Variable',sans-serif;opacity:.75}
      #app{position:fixed;z-index:9;left:760px;top:372px;width:980px;border:1px solid #8888;box-shadow:0 24px 70px #0006}` })
    await p.evaluate((b) => { document.body.insertAdjacentHTML('beforeend', `<div id="lema">Mira qué ocupa tu disco y qué puedes retirar.<small>Linux y Windows 11. En tu equipo, sin telemetría.</small></div><img id="app" src="data:image/webp;base64,${b}">`); dispatchEvent(new Event('resize')) }, img)
    await p.waitForTimeout(900)
    const f = join(dir, `cabecera-${tema}.png`)
    await p.screenshot({ path: f }); webp(f, `cabecera-${tema}.webp`)
    await p.close()
  }
}
if (!que || que === 'demo') {
  const p = await abrirApp('claro', 1120, 700, 'no-preference')
  const cuadros = []
  let graba = true
  const camara = (async () => { while (graba) { const png = await p.screenshot({ type: 'jpeg', quality: 93 }); cuadros.push([performance.now() / 1000, png]) } })()
  const t = (ms) => p.waitForTimeout(ms)
  await t(300); await p.mouse.move(600, 600); await t(900)
  await p.locator('.capa').nth(4).click(); await t(2600)
  await p.keyboard.press('Escape'); await t(1100)
  await p.locator('[data-seccion=objetivo]').click(); await t(1500)
  await p.getByRole('button', { name: '50 GB' }).click().catch(() => p.getByText('50 GB', { exact: true }).click()); await t(2000)
  await p.locator('[data-seccion=copias]').click(); await t(700)
  await p.locator('.pedir .boton').click(); await p.locator('.hoja header .enlace').first().waitFor(); await t(500)
  await p.locator('.hoja header .enlace').first().click(); await t(2200)
  await p.locator('[data-seccion=disco]').click(); await t(1500)
  graba = false; await camara
  // Solo los fotogramas que cambian, cada uno con su duración, a 12 por segundo como mucho.
  const lista = []
  for (const [i, [s, png]] of cuadros.entries()) {
    const hasta = cuadros[i + 1]?.[0] ?? s + 1
    if (lista.length && (png.equals(lista.at(-1).png) || s - lista.at(-1).s < 1 / 13)) { /* igual o demasiado seguido */ }
    else lista.push({ s, png })
    lista.at(-1).hasta = hasta
  }
  const orden = lista.flatMap((c, i) => { const f = join(dir, `d${String(i).padStart(4, '0')}.jpg`); writeFileSync(f, c.png); return ['-delay', String(Math.max(8, Math.round(((lista[i + 1]?.s ?? c.hasta) - c.s) * 100))), f] })
  execFileSync('convert', ['-limit', 'memory', '1GiB', ...orden, '-loop', '0', '-resize', '960x', '+dither', '-colors', '128', '-layers', 'Optimize', sale('demo.gif')])
  console.log(`demo: ${lista.length} fotogramas`)
}
rmSync(dir, { recursive: true })
await nav.close(); app.cerrar(); web.cerrar()
