// Recorre la web construida en un navegador real. `PARTE=piezas|paginas|calidad` lanza solo una parte.
import { readFileSync } from 'node:fs'
import { BASE, abrir, servir } from './util.mjs'

const parte = process.env.PARTE
const axe = readFileSync(new URL('../node_modules/axe-core/axe.min.js', import.meta.url), 'utf8')
const s = await servir()
const nav = await abrir()
let [bien, mal] = [0, 0]
const ok = (n, c, d = '') => { if (c) bien++; else { mal++; console.log(`✗ ${n} ${d}`) } }
const PAGINAS = ['', 'manual/', 'reglas/', 'hoja-de-ruta/']

async function pagina(o = {}) {
  const ctx = await nav.newContext({ viewport: { width: 1280, height: 800 }, ...o })
  const p = await ctx.newPage()
  p.setDefaultTimeout(8000)
  p.fallos = []
  p.fuera = []
  p.on('console', (m) => m.type() === 'error' && p.fallos.push(m.text()))
  p.on('pageerror', (e) => p.fallos.push(String(e)))
  p.on('request', (r) => { if (!r.url().startsWith(s.url.replace(BASE, '')) && !r.url().startsWith('data:') && !r.url().startsWith('blob:')) p.fuera.push(r.url()) })
  p.cerrar = () => ctx.close()
  return p
}
const ir = (p, id) => p.evaluate((i) => { document.documentElement.style.scrollBehavior = 'auto'; const e = document.getElementById(i); const b = e.getBoundingClientRect(); scrollTo(0, scrollY + b.top + (e.classList.contains('fijo') ? Math.max(0, b.height - innerHeight) * 0.5 : 0)) }, id)
const espera = async (f, ms = 6000) => { const t = Date.now(); while (Date.now() - t < ms) { if (await f()) return true; await new Promise((r) => setTimeout(r, 80)) } return false }

async function piezas() {
  const p = await pagina()
  await p.goto(s.url)
  await p.waitForFunction(() => window.lista)
  ok('el nombre se lee entero', (await p.locator('h1').innerText()).includes('Diskspace'))
  ok('la i es el testigo', await espera(() => p.evaluate(() => { const i = document.querySelector('.nombre .i').getBoundingClientRect(); const v = window.testigo.estado.piezas.filter((x) => Math.abs(x.x - i.x - i.width / 2) < 3); return v.length === 40 })))
  await ir(p, 'veredictos')
  await p.locator('#veredictos button', { hasText: 'Protegido' }).click()
  ok('veredicto elegido', (await p.locator('#veredictos .explica').innerText()).includes('no lo borra nunca'))
  ok('la escena cambia', (await p.evaluate(() => window.testigo.estado.escena)) === 'veredictos')
  await p.waitForTimeout(1400)
  // Señalar y pulsar directamente sobre el testigo.
  const punto = await p.evaluate(() => { const e = window.testigo.estado.piezas[0]; return { x: e.x, y: e.y + e.h / 2 } })
  await p.mouse.move(punto.x, punto.y)
  ok('la lámina dice qué capa es', await espera(async () => (await p.locator('.lamina').innerText()).includes('Código fuente')), await p.locator('.lamina').innerText())
  await p.mouse.click(punto.x, punto.y)
  ok('pulsar una capa elige su veredicto', (await p.locator('#veredictos .explica').innerText()).includes('Es tuyo o es único'))
  await ir(p, 'mapa')
  for (const n of ['Grosor', 'Textura', 'Color', 'Grieta', 'Profundidad']) { await p.locator('#mapa .ficha', { hasText: `${n}:` }).click(); ok(`mapa: ${n}`, (await p.locator('#mapa .ficha[aria-pressed=true]').first().innerText()).startsWith(n)) }
  await p.locator('#mapa .ficha', { hasText: 'Color:' }).click()
  const antes = await p.locator('#mapa .explica').innerText()
  ok('el color avanza solo', await espera(async () => (await p.locator('#mapa .explica').innerText()) !== antes))
  await p.locator('#mapa .ficha', { hasText: 'Pausar' }).click()
  const quieto = await p.locator('#mapa .explica').innerText()
  await p.waitForTimeout(2600)
  ok('se puede pausar', (await p.locator('#mapa .explica').innerText()) === quieto)
  await ir(p, 'ficha')
  await p.locator('#ficha .ficha', { hasText: 'Fotos' }).click()
  ok('ficha protegida', (await p.locator('#ficha dl').innerText()).includes('no se puede retirar'))
  ok('cinco preguntas', (await p.locator('#ficha dt').count()) === 5)
  await ir(p, 'reunir')
  await p.locator('#meta').fill('80')
  ok('título vivo', (await p.locator('#reunir h2').innerText()).includes('80'))
  ok('reúne lo pedido', /Reúno (8\d|9\d)/.test(await p.locator('#reunir p[aria-live]').innerText()), await p.locator('#reunir p[aria-live]').innerText())
  await p.locator('#meta').fill('200')
  ok('dice si no llega', (await p.locator('#reunir p[aria-live]').innerText()).includes('solo llego'))
  await p.locator('#meta').fill('20')
  await p.locator('#reunir .boton').click()
  ok('movido', (await p.locator('#reunir p[aria-live]').innerText()).includes('Se liberará al vaciarla'))
  await p.locator('#reunir .boton').click()
  ok('deshecho', (await p.locator('#reunir .boton').innerText()).includes('Mover'))
  await ir(p, 'tamiz')
  for (const [n, v] of [['clave SSH', 'Protegido'], ['Carpeta que nadie', 'Decide tú'], ['Caché en uso', 'En uso']]) {
    await p.locator('#tamiz .selector button', { hasText: n }).click()
    ok(`tamiz: ${n}`, await espera(async () => (await p.locator('.fallo-tamiz b').innerText()).startsWith(v), 7000))
  }
  await ir(p, 'luz')
  const diario = p.locator('.diario')
  const accion = p.locator('#luz .boton')
  for (const [corte, dice] of [['Vuelvo|Lo compruebo', 'No hay nada anotado'], ['Anoto en el historial', 'Sigue en su sitio'], ['Lo muevo', 'Está en la papelera']]) {
    await accion.click()
    await p.waitForFunction((t) => new RegExp(t).test(document.querySelector('.diario').textContent), corte)
    await accion.click()
    ok('se apaga', await p.locator('.via.apagada').isVisible())
    await accion.click()
    ok(`tras el corte: ${dice}`, (await diario.innerText()).includes(dice), await diario.innerText())
  }
  await p.locator('#luz .ficha').click()
  await accion.click()
  ok('lo cambiado se omite', await espera(async () => (await diario.innerText()).includes('Ha cambiado desde')))
  await ir(p, 'terminal')
  ok('la terminal arranca sola', await espera(async () => (await p.locator('.salida').innerText()).includes('Listo para retirar: 619 MB'), 9000))
  await p.locator('#orden').fill('duplicados')
  await p.keyboard.press('Enter')
  ok('orden escrita', await espera(async () => (await p.locator('.salida').innerText()).includes('boda (1).jpg')))
  await p.locator('#orden').press('ArrowUp')
  ok('memoria de órdenes', (await p.locator('#orden').inputValue()) === 'duplicados')
  await p.locator('#orden').fill('rm -rf /')
  await p.keyboard.press('Enter')
  ok('lo no grabado se dice', await espera(async () => (await p.locator('.salida').innerText()).includes('no está grabada')))
  await ir(p, 'app')
  await p.locator('#app .ficha', { hasText: 'Duplicados' }).click()
  ok('captura de la sección', (await p.locator('.tira img').first().getAttribute('src')).includes('copias'))
  await p.locator('#app .boton').click()
  const f = p.frameLocator('.ventana iframe')
  ok('la app real abre en esa sección', await espera(() => f.locator('[data-seccion=copias][aria-current=page]').count(), 9000))
  await p.locator('#app .ficha', { hasText: 'Disco' }).click()
  ok('los botones mandan en la app', await espera(() => f.locator('.capa').count(), 6000))
  await p.locator('#app .boton').click()
  await ir(p, 'millon')
  const t0 = Date.now()
  await p.waitForFunction(() => document.querySelector('.cuenta').textContent !== '0')
  await p.waitForFunction(() => document.querySelector('.cuenta').textContent === '1.000.000', null, { timeout: 12000 })
  const seg = (Date.now() - t0) / 1000
  ok('el millón dura lo que dice', seg > 3 && seg < 9, `${seg} s`)
  await p.locator('.sonda button').click()
  await p.locator('.sonda a', { hasText: 'Superficie' }).click()
  ok('la sonda lleva arriba', await espera(() => p.evaluate(() => scrollY < 60)))
  ok('sin errores en la portada', !p.fallos.length, p.fallos.join(' | '))
  ok('sin conexiones a otros sitios', !p.fuera.length, p.fuera.join(' '))
  await p.cerrar()
}

async function paginas() {
  const p = await pagina({ permissions: ['clipboard-read', 'clipboard-write'] })
  await p.goto(`${s.url}manual/`)
  await p.waitForFunction(() => window.lista)
  await p.locator('#orden-scan .ficha', { hasText: '--json' }).click()
  await p.locator('#orden-scan .ficha', { hasText: '--niveles' }).click()
  ok('monta la orden', (await p.locator('#orden-scan .linea-orden code').innerText()).trim() === 'diskspace scan ~ --json --niveles 3', await p.locator('#orden-scan .linea-orden code').innerText())
  await p.locator('#orden-scan .linea-orden .ficha').click()
  ok('la copia', (await p.evaluate(() => navigator.clipboard.readText())) === 'diskspace scan ~ --json --niveles 3')
  await p.locator('#busqueda .mando', { hasText: 'edad' }).locator('select').selectOption('>1a')
  await p.locator('#busqueda .mando', { hasText: 'tipo' }).locator('button').click()
  ok('monta la búsqueda', (await p.locator('#busqueda .linea-orden code').nth(1).innerText()) === "diskspace buscar -- '-tipo:video' 'tamaño:>1GB' 'edad:>1a'", await p.locator('#busqueda .linea-orden code').nth(1).innerText())
  await p.locator('.busca input').fill('kerberos')
  ok('busca sin resultados', (await p.locator('.pila li.fuera').count()) === 14)
  await p.locator('.busca input').fill('papelera')
  const n = await p.locator('.pila li:not(.fuera)').count()
  ok('busca en el manual', n > 2 && n < 14, String(n))
  await p.locator('.busca input').fill('')
  await p.locator('#instalar .ficha', { hasText: 'Windows 11' }).click()
  ok('instalar en Windows', (await p.locator('#instalar').innerText()).includes('x64-setup.exe'))
  await p.locator('aside button').click()
  await p.reload()
  ok('recuerda la lectura a oscuras', await espera(() => p.locator('.pagina.noche').count()))
  await p.locator('aside button').click()
  await p.locator('.pila a', { hasText: 'Seguridad' }).click()
  ok('el índice marca dónde estás', await espera(async () => (await p.locator('.pila a[aria-current]').innerText()) === 'Seguridad'))
  ok('sin errores en el manual', !p.fallos.length, p.fallos.join(' | '))

  await p.goto(`${s.url}reglas/`)
  await p.waitForFunction(() => window.lista)
  const total = await p.locator('.regla').count()
  ok('todas las reglas', total === 84, String(total))
  await p.locator('.busca input').fill('node_modules')
  await p.locator('.regla > button').first().click()
  ok('detalle de una regla', (await p.locator('.detalle').innerText()).includes('package.json'))
  await p.locator('.busca input').fill('zzzz')
  ok('sin coincidencias lo explica', (await p.locator('main p[aria-live]').innerText()).includes('Prueba con menos filtros'))
  await p.locator('.busca input').fill('')
  await p.locator('.ficha', { hasText: 'Windows' }).click()
  ok('filtra por sistema', (await p.locator('.regla').count()) < total)
  ok('sin errores en las reglas', !p.fallos.length, p.fallos.join(' | '))

  await p.goto(`${s.url}hoja-de-ruta/`)
  await p.waitForFunction(() => window.lista)
  ok('mejoras', (await p.locator('.flota').count()) > 12)
  await p.locator('#pendiente summary').first().click()
  ok('lo pendiente se abre', await p.locator('#pendiente details[open] li').first().isVisible())
  ok('sin errores en la hoja de ruta', !p.fallos.length, p.fallos.join(' | '))
  const r = await p.goto(`${s.url}no-existe`)
  ok('404 propia', r.status() === 404 && (await p.locator('h1').innerText()).includes('Aquí no hay nada'))

  // Enlaces internos y anclas.
  const vistos = new Set()
  for (const d of PAGINAS) {
    await p.goto(s.url + d)
    for (const h of await p.locator('a[href]').evaluateAll((v) => v.map((a) => a.href))) if (h.startsWith(s.url)) vistos.add(h)
  }
  for (const h of vistos) {
    const u = new URL(h)
    const res = await fetch(u.origin + u.pathname)
    const html = await res.text()
    ok(`enlace ${u.pathname}${u.hash}`, res.status === 200 && (!u.hash || html.includes(`id="${u.hash.slice(1)}"`)))
  }
  await p.cerrar()
  // Sin JavaScript se lee todo.
  const q = await pagina({ javaScriptEnabled: false })
  for (const [d, t] of [['', 'Cinco respuestas'], ['manual/', '--otro-nombre'], ['reglas/', 'Una regla por dentro'], ['hoja-de-ruta/', 'macOS de verdad']]) {
    await q.goto(s.url + d)
    ok(`sin JavaScript: /${d}`, (await q.locator('main').innerText()).includes(t))
    ok(`sin JavaScript se ven los títulos: /${d}`, await q.locator('h1').first().evaluate((e) => getComputedStyle(e).opacity === '1'))
  }
  await q.cerrar()
}

async function calidad() {
  const tareas = PAGINAS.map((d) => async () => {
    for (const reducedMotion of ['reduce']) {
      const p = await pagina({ reducedMotion })
      await p.goto(s.url + d)
      await p.waitForFunction(() => window.lista)
      await p.evaluate(async () => { for (let y = 0; y < document.body.scrollHeight; y += innerHeight) { scrollTo(0, y); await new Promise((r) => setTimeout(r, 40)) } })
      await p.evaluate(axe)
      const r = await p.evaluate(() => window.axe.run(document, { resultTypes: ['violations'], runOnly: ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa', 'best-practice'] }))
      ok(`accesibilidad /${d}`, !r.violations.length, r.violations.map((v) => `${v.id} ×${v.nodes.length}: ${v.nodes.slice(0, 3).map((n) => `${n.target} ${n.any[0]?.message ?? ''}`).join(' ; ')}`).join('\n   '))
      if (d === 'manual/') { await p.locator('aside button').click(); const k = await p.evaluate(() => window.axe.run(document, { runOnly: ['color-contrast'] })); ok('contraste a oscuras', !k.violations.length, k.violations[0]?.nodes.slice(0, 4).map((n) => n.target).join(' ')) }
      for (const [w, h] of [[320, 640], [390, 844], [768, 1024], [1024, 768], [1280, 720], [1920, 1080], [2560, 1440]]) {
        await p.setViewportSize({ width: w, height: h })
        await p.waitForTimeout(90)
        const v = await p.evaluate(() => ({ ancho: document.documentElement.scrollWidth, alto: innerHeight, altos: innerWidth > 900 && innerHeight > 640 ? [...document.querySelectorAll('.fijo > .escena')].filter((e) => e.scrollHeight > innerHeight + 2).map((e) => `${e.parentElement.id} ${e.scrollHeight}`) : [], sale: [...document.querySelectorAll('main *, footer *, header *')].filter((e) => { const b = e.getBoundingClientRect(); return b.width && b.right > innerWidth + 1 && !e.closest('.rueda, .linea-orden, .salida, .bloque, .borde, .marco, .oculto, .via') }).slice(0, 3).map((e) => `${e.tagName}.${e.className}`) }))
        ok(`sin desborde /${d} ${w}×${h}`, v.ancho <= w && !v.sale.length, `${v.ancho} ${v.sale}`)
        ok(`cada escena cabe /${d} ${w}×${h}`, !v.altos.length, v.altos.join(', '))
      }
      ok(`sin errores /${d}`, !p.fallos.length, p.fallos.join(' | '))
      await p.cerrar()
    }
  })
  await Promise.all(tareas.map((t) => t()))
  // Teclado: el salto al contenido y el foco visible.
  const p = await pagina()
  await p.goto(s.url)
  await p.waitForFunction(() => window.lista)
  await p.keyboard.press('Tab')
  ok('el primer tabulador ofrece saltar', await p.evaluate(() => document.activeElement.className === 'salto'))
  const vistos = new Set()
  for (let i = 0; i < 60; i++) { await p.keyboard.press('Tab'); vistos.add(await p.evaluate(() => document.activeElement.textContent.slice(0, 30))) }
  ok('el foco no se atasca', vistos.size > 35, String(vistos.size))
  await p.cerrar()
}

const PARTES = { piezas, paginas, calidad }
for (const [n, f] of Object.entries(PARTES)) if (!parte || parte === n) await f().catch((e) => { mal++; console.log(`✗ ${n}: ${String(e).slice(0, 600)}`) })
await nav.close()
s.cerrar()
console.log(`${parte ?? 'todo'}: ${bien} bien, ${mal} mal`)
process.exit(mal ? 1 : 0)
