// Mide los fotogramas al recorrer la portada y en reposo. Informa; no bloquea.
import { abrir, servir } from './util.mjs'
const s = await servir()
const nav = await abrir()
const p = await nav.newPage({ viewport: { width: 1440, height: 900 } })
await p.goto(s.url)
await p.waitForFunction(() => window.lista)
await p.waitForTimeout(1800)
const r = await p.evaluate(async () => {
  document.documentElement.style.scrollBehavior = 'auto'
  const d = []
  let antes = performance.now()
  const alto = document.body.scrollHeight - innerHeight
  await new Promise((fin) => { const f = (t) => { d.push(t - antes); antes = t; scrollBy(0, alto / 720); if (scrollY < alto - 2 && d.length < 2000) requestAnimationFrame(f); else fin() }; requestAnimationFrame(f) })
  d.sort((a, b) => a - b)
  const q = (k) => Math.round(d[Math.floor(d.length * k)])
  return { fotogramas: d.length, mediana: q(0.5), p95: q(0.95), p99: q(0.99), peor: Math.round(d.at(-1)) }
})
console.log('recorrido completo (ms por fotograma):', JSON.stringify(r))
await p.evaluate(() => scrollTo(0, 0))
await p.waitForTimeout(13000)
const n = await p.evaluate(() => new Promise((ok) => { let k = 0; const o = window.requestAnimationFrame; window.requestAnimationFrame = (f) => { k++; return o.call(window, f) }; setTimeout(() => { window.requestAnimationFrame = o; ok(k) }, 2000) }))
console.log('fotogramas pedidos en 2 s de reposo:', n)
await nav.close()
s.cerrar()
