// Secuencias de las animaciones: node pruebas/fotogramas.mjs <destino>
import { mkdirSync } from 'node:fs'
import { capa, navegador, pagina, servir } from './util.mjs'
const destino = process.argv[2] ?? 'fotogramas'
mkdirSync(destino, { recursive: true })
const s = await servir()
const nav = await navegador()
// Reloj controlado: cada captura cae en un instante exacto de la animación.
async function secuencia(nombre, preparar, accion, instantes) {
  const p = await pagina(nav, s.url, { ancho: 1280, alto: 800, reducido: false })
  await preparar(p)
  await p.waitForTimeout(500)
  await p.evaluate(() => {
    const real = performance.now()
    window.__t = real
    performance.now = () => window.__t
    const raf = window.requestAnimationFrame.bind(window)
    window.requestAnimationFrame = (f) => raf(() => f(window.__t))
  })
  await accion(p)
  await p.waitForTimeout(150)
  let previo = 0
  for (const ms of instantes) {
    await p.evaluate((d) => (window.__t += d), ms - previo)
    previo = ms
    await p.waitForTimeout(120)
    await p.screenshot({ path: `${destino}/${nombre}_${String(ms).padStart(4, '0')}.png` })
  }
  await p.context().close()
}
const nada = async () => {}
await Promise.all([
  secuencia('abrir', nada, (p) => capa(p, 'Dependencias de 14').evaluate((b) => b.dispatchEvent(new MouseEvent('dblclick', { bubbles: true }))), [0, 210, 420]),
  secuencia('asentar', (p) => p.locator('.acciones .principal').click(), (p) => p.locator('.bandeja footer .principal').evaluate((b) => b.click()), [0, 250, 500, 900]),
])
await nav.close()
s.cerrar()
