// Recorridos con teclado y ratón, accesibilidad (axe) y fluidez.
// Uso: node pruebas/recorridos.mjs [filtro | fluidez]
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { capa, navegador, pagina, servir } from './util.mjs'

const s = await servir()
const nav = await navegador()
const axe = readFileSync(new URL('../node_modules/axe-core/axe.min.js', import.meta.url), 'utf8')
const espera = (p, ms = 150) => p.waitForTimeout(ms)
/** Límites de velocidad: en un equipo compartido (CI) solo avisan, porque miden la máquina y no la app. */
const rapido = (ok, m) => { if (ok) return; if (!process.env.CI) assert.fail(m); console.log(`::warning::Más lento de lo previsto: ${m}`) }
let mal = 0
async function prueba(nombre, f) {
  const t = performance.now()
  try {
    const nota = await Promise.race([f(), new Promise((_, no) => setTimeout(no, 40_000, new Error('más de 40 s')))])
    console.log(`ok    ${nombre}${nota ? ` — ${nota}` : ''} (${Math.round(performance.now() - t)} ms)`)
  } catch (e) {
    mal++
    console.log(`FALLA ${nombre}\n      ${String(e.message).split('\n').slice(0, 12).join('\n      ')}`)
  }
}
const cierra = async (p) => { assert.deepEqual(p.fallos, []); await p.context().close() }

const proponer = async (p) => { await p.getByRole('button', { name: 'Revisar la propuesta' }).click(); await p.waitForSelector('.revision') }

const ir = async (p, seccion) => { await p.locator(`[data-seccion=${seccion}]`).click(); await espera(p) }

const PRUEBAS = [
  ['propuesta en dos decisiones, papelera y deshacer', async () => {
    const p = await pagina(nav, s.url)
    const antes = await p.locator('.pie').allInnerTexts()
    await p.getByRole('button', { name: 'Revisar la propuesta' }).click()
    await p.getByRole('heading', { name: 'Revisa antes de mover' }).waitFor()
    await p.getByText('Se libera ahora: 0 GB').waitFor()
    await p.getByRole('button', { name: 'Mover a la papelera' }).click()
    await p.getByText('Movido a la papelera: 14,2').waitFor()
    await p.getByText('Liberado: 0 GB').waitFor()
    assert.notDeepEqual(await p.locator('.pie').allInnerTexts(), antes)
    await p.getByRole('button', { name: 'Deshacer' }).click()
    await p.getByRole('button', { name: 'Revisar la propuesta' }).waitFor()
    await espera(p)
    assert.deepEqual(await p.locator('.pie').allInnerTexts(), antes)
    await cierra(p)
  }],
  ['quitar un elemento del plan lo deja en su sitio', async () => {
    const p = await pagina(nav, s.url)
    await proponer(p)
    const filas = await p.locator('.revision li').count()
    const nombre = await p.locator('.revision li .nombre').first().innerText()
    await p.getByRole('button', { name: `No mover: ${nombre}` }).click()
    assert.equal(await p.locator('.revision li').count(), filas, 'la fila sigue ahí para poder volver a incluirla')
    await p.getByRole('button', { name: 'Mover a la papelera' }).click()
    await p.getByText('Movido a la papelera').waitFor()
    await p.getByRole('button', { name: 'Historial' }).click()
    assert.equal(await p.locator('.elemento').count(), filas - 1)
    assert.equal(await p.locator('.elemento .nombre', { hasText: nombre }).count(), 0)
    await cierra(p)
  }],
  ['éxito parcial: dice qué no se tocó y por qué', async () => {
    const p = await pagina(nav, s.url, { percance: 'parcial' })
    await proponer(p)
    await p.getByRole('button', { name: 'Mover a la papelera' }).click()
    await p.getByText('2 elementos no se han tocado').waitFor()
    await p.getByText('Ha cambiado desde que lo revisaste').waitFor()
    await p.getByText('Un programa lo está usando').waitFor()
    await cierra(p)
  }],
  ['detener a mitad conserva lo movido y se puede deshacer', async () => {
    const p = await pagina(nav, s.url, { percance: 'lenta' })
    const antes = await p.locator('.pie').allInnerTexts()
    await proponer(p)
    await p.getByRole('button', { name: 'Mover a la papelera' }).click()
    await p.getByRole('progressbar').waitFor()
    await espera(p, 500)
    await p.keyboard.press('Escape')
    assert.equal(await p.getByRole('progressbar').count(), 1, 'Escape no esconde una operación en marcha')
    await p.getByRole('button', { name: 'Detener' }).click()
    await p.getByText('Lo has detenido antes de terminar').waitFor()
    await p.getByRole('button', { name: 'Deshacer' }).click()
    await p.getByText('Movido a la papelera').waitFor({ state: 'detached' }); await espera(p)
    assert.deepEqual(await p.locator('.pie').allInnerTexts(), antes)
    await cierra(p)
  }],
  ['al restaurar no sobrescribe: ofrece otro nombre', async () => {
    const p = await pagina(nav, s.url, { percance: 'ocupado' })
    await proponer(p)
    await p.getByRole('button', { name: 'Mover a la papelera' }).click()
    await p.getByRole('button', { name: 'Deshacer' }).click()
    await p.getByText('1 elemento sigue en la papelera').waitFor()
    await p.getByText('No la sobrescribo').waitFor()
    await p.getByRole('button', { name: 'Restaurar con otro nombre' }).click()
    await p.getByText('No la sobrescribo').waitFor({ state: 'detached' })
    await cierra(p)
  }],
  ['borrar para siempre exige mantener pulsado, o dos pulsaciones de teclado', async () => {
    const p = await pagina(nav, s.url)
    await proponer(p)
    assert.equal(await p.getByRole('button', { name: /Borrar para siempre \d/ }).isVisible(), false, 'no está a la vista por defecto')
    await p.locator('.siempre summary').click()
    const b = p.locator('.mantener')
    const { x, y, width, height } = await b.boundingBox()
    await p.mouse.move(x + width / 2, y + height / 2)
    await p.mouse.down(); await espera(p, 700); await p.mouse.up(); await espera(p, 1200)
    assert.equal(await b.count(), 1, 'soltar antes de tiempo no borra')
    await b.focus()
    await p.keyboard.press('Enter')
    await p.keyboard.press('Enter')
    assert.match(await b.innerText(), /Pulsa otra vez/, 'dos pulsaciones seguidas sin querer no confirman')
    await espera(p, 500)
    await p.keyboard.press('Enter')
    await p.getByText('Borrado para siempre: 14,2').waitFor()
    await p.getByText('medido en el disco').waitFor()
    assert.equal(await p.getByRole('button', { name: 'Deshacer' }).count(), 0)
    await cierra(p)
  }],
  ['el contenido propio se borra para siempre solo tras leer los riesgos', async () => {
    const p = await pagina(nav, s.url)
    await capa(p, 'Proyectos de vídeo').focus(); await p.keyboard.press('Space')
    await p.getByRole('button', { name: 'Revisar antes de mover' }).click()
    await p.locator('.siempre summary').click()
    await p.getByText('No hay vuelta atrás').waitFor()
    assert.equal(await p.locator('.mantener').count(), 0, 'cerrado hasta desbloquearlo')
    const llave = p.getByRole('checkbox', { name: 'quiero borrar también lo mío' })
    await llave.check()
    await p.getByRole('button', { name: /^Borrar para siempre [2-9] elementos \(/ }).waitFor()
    await p.locator('.revision .lista li button').first().click()
    assert.equal(await llave.isChecked(), false, 'si cambia la lista hay que volver a mirarla')
    assert.equal(await p.locator('.mantener').count(), 0)
    await llave.check()
    await p.locator('.mantener').focus(); await p.keyboard.press('Enter'); await espera(p, 500); await p.keyboard.press('Enter')
    await p.getByText(/^Borrado para siempre: /).first().waitFor()
    // El permiso no se queda puesto para la siguiente vez.
    await espera(p, 1200); await capa(p, 'Grabaciones de pantalla').focus(); await p.keyboard.press('Space')
    await p.getByRole('button', { name: 'Revisar antes de mover' }).click()
    await p.locator('.siempre summary').click()
    assert.equal(await llave.isChecked(), false)
    assert.equal(await p.locator('.mantener').count(), 0)
    await cierra(p)
  }],
  ['lo que no cabe en la papelera se avisa antes, con la salida a la vista', async () => {
    const p = await pagina(nav, s.url, { percance: 'no-cabe' })
    await capa(p, 'Proyectos de vídeo').focus(); await p.keyboard.press('Space')
    await p.getByRole('button', { name: 'Revisar antes de mover' }).click()
    await p.getByRole('heading', { name: 'No pueden ir a la papelera' }).waitFor()
    assert.equal(await p.getByRole('button', { name: 'Mover a la papelera' }).count(), 0)
    assert.ok(await p.getByRole('checkbox', { name: 'quiero borrar también lo mío' }).isVisible())
    await cierra(p)
  }],
  ['vaciar solo lo de Diskspace libera espacio y ya no se puede deshacer', async () => {
    const p = await pagina(nav, s.url)
    await proponer(p)
    await p.getByRole('button', { name: 'Mover a la papelera' }).click()
    const libre = () => p.locator('.barra .disco span').first().innerText()
    const antes = await libre()
    await p.getByRole('button', { name: 'Vaciar lo que he movido' }).click()
    const { x, y, width, height } = await p.locator('.mantener').boundingBox()
    await p.mouse.move(x + width / 2, y + height / 2); await p.mouse.down()
    await p.getByText('Borrado para siempre: 14,2').waitFor(); await p.mouse.up()
    assert.notEqual(await libre(), antes)
    assert.equal(await p.getByRole('button', { name: 'Deshacer' }).count(), 0)
    await cierra(p)
  }],
  ['sin sitio para el registro no se toca nada y se explica', async () => {
    const p = await pagina(nav, s.url, { percance: 'lleno' })
    const antes = await p.locator('.pie').allInnerTexts()
    await proponer(p)
    await p.getByRole('button', { name: 'Mover a la papelera' }).click()
    await p.getByText('No queda espacio ni para anotar').waitFor()
    await p.keyboard.press('Escape'); await espera(p)
    assert.deepEqual(await p.locator('.pie').allInnerTexts(), antes)
    await cierra(p)
  }],
  ['tras un cierre a mitad lo cuenta, y el historial permite restaurar y exportar', async () => {
    const p = await pagina(nav, s.url, { percance: 'cierre' })
    await p.getByText('se cerró en mitad de una operación').waitFor()
    await p.getByText('El historial estaba dañado').waitFor()
    await p.getByRole('button', { name: 'Ver el historial' }).click()
    await p.getByText('Diskspace se cerró antes de terminar').first().waitFor()
    await p.getByText('Qué comprobé entonces').first().click()
    await p.getByRole('button', { name: 'CSV' }).click()
    await p.getByText('diskspace-historial-2026-12-20.csv').waitFor()
    await p.getByRole('button', { name: 'Restaurar todo' }).click()
    await p.locator('.elemento').getByText('Restaurado').first().waitFor()
    await cierra(p)
  }],
  ['sin registro se puede mirar pero no retirar', async () => {
    const p = await pagina(nav, s.url, { percance: 'sin-registro' })
    await p.getByText('No puedo abrir el historial').waitFor()
    assert.equal(await p.getByRole('button', { name: 'Revisar la propuesta' }).isDisabled(), true)
    await cierra(p)
  }],
  ['primer arranque: elegir, leer, pausar, seguir y ver el resultado', async () => {
    const p = await pagina(nav, s.url, { escena: '' })
    await p.keyboard.press('Tab')
    while (!/Volumen/.test(await p.evaluate(() => document.activeElement.innerText))) await p.keyboard.press('Tab')
    await p.keyboard.press('Enter')
    await p.getByRole('button', { name: 'Pausar' }).click()
    await p.getByText('Lectura en pausa').waitFor()
    await espera(p, 300)
    const cifra = () => p.locator('.leidos').innerText()
    const antes = await cifra()
    await espera(p, 600)
    assert.equal(await cifra(), antes, 'en pausa no avanza')
    await p.getByRole('button', { name: 'Continuar' }).click()
    await p.getByText('Hay 12 ubicaciones que no pude leer').waitFor({ timeout: 9000 })
    assert.equal(await p.locator('.pie').count(), 7)
    await p.getByRole('button', { name: 'Analizar de nuevo' }).click()
    await p.getByRole('button', { name: 'Volver al resultado' }).click()
    assert.equal(await p.locator('.pie').count(), 7)
    await cierra(p)
  }],
  ['detener avisa de que faltan datos y durante la lectura no se puede seleccionar', async () => {
    const p = await pagina(nav, s.url, { escena: '' })
    await p.locator('.eleccion li button').first().click()
    const sitio = async () => { const { x, y } = await p.locator('.acciones .principal').boundingBox(); return [x, y] }
    const antes = await sitio()
    await p.locator('.capa').first().waitFor()
    await espera(p, 700)
    assert.deepEqual(await sitio(), antes, 'los botones no se mueven mientras aparecen testigos')
    await p.locator('.capa').first().focus()
    await p.keyboard.press('Space'); await p.keyboard.press('i'); await p.keyboard.press('Enter')
    assert.equal(await p.locator('aside').count(), 0)
    await p.getByRole('button', { name: 'Detener y ver lo leído' }).click()
    await p.getByText('faltan datos').waitFor()
    assert.equal(await p.locator('.desglose').getByText('Listo para retirar').count(), 0)
    await cierra(p)
  }],
  ['deshacer interrumpe el asentamiento', async () => {
    const p = await pagina(nav, s.url, { reducido: false })
    const antes = await p.locator('.pie').allInnerTexts()
    await proponer(p)
    await p.getByRole('button', { name: 'Mover a la papelera' }).click()
    await p.getByRole('button', { name: 'Deshacer' }).click()
    await espera(p, 1900)
    assert.deepEqual(await p.locator('.pie').allInnerTexts(), antes)
    assert.equal(await p.locator('aside').count(), 0)
    await cierra(p)
  }],
  ['mapa completo con teclado', async () => {
    const p = await pagina(nav, s.url)
    await capa(p, 'Código fuente').focus()
    for (let i = 0; i < 4; i++) await p.keyboard.press('ArrowDown')
    const foco = () => p.evaluate(() => document.activeElement.getAttribute('aria-label'))
    assert.match(await foco(), /^Dependencias de 14/)
    await p.keyboard.press('Space')
    assert.match(await foco(), /Incluido en la bandeja/)
    await p.keyboard.press('Space')
    await p.keyboard.press('Enter'); await espera(p)
    assert.match(await foco(), /^tienda-2024/)
    await p.keyboard.press('ArrowRight')
    await p.keyboard.press('i')
    assert.equal(await p.locator('.ficha').count(), 1)
    await p.keyboard.press('Escape')
    assert.equal(await p.locator('.ficha').count(), 0)
    await p.keyboard.press('Escape'); await espera(p)
    assert.equal(await p.locator('.pie').count(), 7)
    assert.match(await foco() ?? '', /^Dependencias de 14/, 'al volver, el foco regresa a la capa abierta')
    await cierra(p)
  }],
  ['lo protegido y lo que está en uso no se seleccionan', async () => {
    const p = await pagina(nav, s.url)
    for (const n of ['Biblioteca de fotos', 'Aplicaciones instaladas', 'Sistema operativo']) {
      await capa(p, n).focus()
      await p.keyboard.press('Space')
    }
    assert.equal(await p.locator('aside').count(), 0)
    await cierra(p)
  }],
  ['lo que está en uso se desbloquea leyendo el riesgo, y entonces se puede retirar', async () => {
    const p = await pagina(nav, s.url)
    await capa(p, 'Datos de aplicaciones').focus(); await p.keyboard.press('i')
    await p.getByRole('button', { name: 'Quitar el bloqueo…' }).click()
    await p.getByText('Lo que lo menciona dejará de funcionar').waitFor()
    await p.getByText('Quitar el bloqueo no borra nada').waitFor()
    assert.equal(await p.locator('.bandeja').count(), 0)
    await p.getByRole('button', { name: 'Quitar el bloqueo', exact: true }).click()
    await p.locator('.ficha').getByRole('button', { name: 'Añadir a la bandeja' }).click()
    await p.getByRole('button', { name: 'Revisar antes de mover' }).click()
    await p.getByText('Has quitado su bloqueo').first().waitFor()
    await p.getByRole('button', { name: 'Mover a la papelera' }).waitFor()
    await cierra(p)
  }],
  ['si un programa lo tiene abierto, dice cuál y le pide que se cierre', async () => {
    const p = await pagina(nav, s.url, { percance: 'abierto' })
    await capa(p, 'Datos de aplicaciones').focus(); await p.keyboard.press('i')
    await p.getByRole('button', { name: 'Quitar el bloqueo…' }).click()
    await p.getByRole('button', { name: 'Quitar el bloqueo', exact: true }).click()
    await p.getByText('Reproductor').waitFor(); await p.getByText('(ciérralo tú)').waitFor()
    await p.getByRole('button', { name: 'Comprobar de nuevo' }).click()
    await p.getByRole('button', { name: 'Pedirle que se cierre' }).click()
    await p.locator('.ficha').getByRole('button', { name: 'Añadir a la bandeja' }).waitFor()
    await cierra(p)
  }],
  ['lo protegido no ofrece quitar el bloqueo', async () => {
    const p = await pagina(nav, s.url)
    await capa(p, 'Biblioteca de fotos').focus(); await p.keyboard.press('i')
    await p.getByText('No se puede añadir: está protegido').waitFor()
    assert.equal(await p.getByRole('button', { name: /Quitar el bloqueo/ }).count(), 0)
    await cierra(p)
  }],
  ['padre e hijo no se cuentan dos veces', async () => {
    const p = await pagina(nav, s.url)
    await capa(p, 'Proyectos de vídeo').dblclick(); await espera(p)
    await capa(p, 'Boda').focus(); await p.keyboard.press('Space')
    await p.keyboard.press('ArrowUp'); await p.keyboard.press('Space'); await espera(p)
    assert.match(await p.locator('.suma').innerText(), /^28,4.*1 elemento$/s)
    await cierra(p)
  }],
  ['la lista ofrece lo mismo que el mapa, con 512.700 archivos dentro', async () => {
    const p = await pagina(nav, s.url)
    await p.keyboard.press('Control+l')
    await p.getByRole('button', { name: 'Ver qué contiene: Dependencias de 14' }).click(); await espera(p)
    await p.getByRole('button', { name: 'Ver qué contiene: tienda-2024' }).click(); await espera(p)
    const filas = Number(await p.getByRole('grid').getAttribute('aria-rowcount'))
    assert.ok(filas > 100_000, `${filas} filas`)
    await p.keyboard.press('End'); await espera(p, 300)
    assert.ok(await p.locator(`#fila-${filas - 2} .nombre`).isVisible())
    await p.keyboard.press('Space')
    assert.equal(await p.locator('.bandeja li').count(), 1)
    assert.ok((await p.locator('.recorrido .fila').count()) < 60, 'solo existen las filas visibles')
    await cierra(p)
    return `${filas - 1} filas, las visibles en el DOM`
  }],
  ['sin conexiones fuera de la propia app', async () => {
    const p = await pagina(nav, s.url)
    const fuera = []
    p.on('request', (r) => !r.url().startsWith(s.url) && fuera.push(r.url()))
    await p.reload(); await espera(p, 400)
    assert.deepEqual(fuera, [])
    await cierra(p)
  }],
  ['necesito 20 GB: combinación, motivos y revisión en tres decisiones', async () => {
    const p = await pagina(nav, s.url)
    await p.getByRole('button', { name: 'Necesito una cantidad concreta' }).click()
    await p.getByRole('heading', { name: /^Reúno 2\d(,\d)? GB con \d+ elementos/ }).waitFor()
    const filas = p.locator('.filas > li')
    const cuantas = await filas.count()
    assert.ok(cuantas > 1)
    for (const f of await filas.all()) assert.match(await f.innerText(), /No he encontrado nada que lo necesite|Hace falta para llegar|Es de lo último que elijo/)
    assert.equal(await filas.filter({ hasText: 'Decide tú' }).count(), 0)
    await p.getByRole('button', { name: 'Revisar antes de mover' }).click()
    await p.getByRole('heading', { name: 'Revisa antes de mover' }).waitFor()
    assert.equal(await p.locator('.revision li').count(), cuantas)
    await p.keyboard.press('Escape')
    await p.getByRole('heading', { name: '¿Cuánto espacio necesitas?' }).waitFor()
    await p.getByRole('button', { name: 'Revisar antes de mover' }).click()
    await p.getByRole('button', { name: 'Mover a la papelera' }).click()
    await p.getByText('Movido a la papelera: 2').waitFor()
    await cierra(p)
  }],
  ['si no llega sin tocar lo personal, lo dice', async () => {
    const p = await pagina(nav, s.url)
    await ir(p, 'objetivo')
    await p.getByRole('spinbutton').fill('400')
    await p.getByRole('heading', { name: /^Sin tocar nada tuyo solo llego a .* de 400 GB/ }).waitFor()
    await p.getByText(/que solo puedes decidir tú/).waitFor()
    await p.getByRole('button', { name: 'Ver lo que depende de ti' }).click()
    await p.locator('.recorrido .fila').first().waitFor()
    assert.match(await p.locator('.recorrido .fila').first().innerText(), /Decide tú/)
    await ir(p, 'objetivo')
    assert.equal(await p.getByRole('spinbutton').inputValue(), '400', 'lo escrito se conserva')
    await p.getByRole('spinbutton').fill('')
    await p.getByText('Escribe una cantidad mayor que cero').waitFor()
    assert.equal(await p.getByRole('button', { name: 'Revisar antes de mover' }).count(), 0)
    await cierra(p)
  }],
  ['búsqueda: filtros, lenguaje, dudas, sin resultados y bandeja', async () => {
    const p = await pagina(nav, s.url)
    await p.keyboard.press('Control+f')
    const campo = p.getByRole('textbox', { name: 'Nombre o filtros' })
    assert.equal(await campo.inputValue(), 'tamaño:>100MB', 'empieza por los archivos grandes')
    assert.ok(await campo.evaluate((e) => e === document.activeElement))
    await p.getByLabel('Tipo').selectOption({ label: 'Vídeos' })
    await p.getByLabel('Sin cambios').selectOption({ label: 'Más de 6 meses' })
    assert.equal(await campo.inputValue(), 'tamaño:>100MB tipo:video edad:>6m')
    await espera(p, 400)
    const filas = p.locator('.recorrido .fila')
    assert.ok((await filas.count()) > 3)
    await campo.fill('tipo:video tamaño:>0,1GB color:rojo'); await espera(p, 400)
    await p.getByText('No entiendo «color:rojo»').waitFor()
    assert.equal(await p.locator('search select').nth(1).evaluate((e) => e.selectedOptions[0].text), 'Lo escrito: >0,1GB')
    await p.getByRole('grid').focus(); await p.keyboard.press('Space')
    assert.equal(await p.locator('.bandeja li').count(), 1)
    await p.keyboard.press('i')
    await p.getByRole('button', { name: 'Abrir ubicación' }).click()
    await p.getByText('He pedido a tu explorador').waitFor({ state: 'attached' })
    await campo.fill('nadasellamaasi')
    await p.getByText('Nada coincide con esa búsqueda').waitFor()
    await cierra(p)
  }],
  ['un hallazgo dentro de algo ya elegido no se cuenta dos veces', async () => {
    const p = await pagina(nav, s.url)
    await capa(p, 'Dependencias de 14').press('Space')
    await ir(p, 'buscar')
    await p.getByRole('textbox', { name: 'Nombre o filtros' }).fill('tienda-2024'); await espera(p, 400)
    assert.equal(await p.locator('.recorrido input').first().isChecked(), true)
    await p.locator('.recorrido input').first().click()
    assert.equal(await p.locator('aside').count(), 0, 'quitarlo quita lo que lo contiene')
    await p.locator('.recorrido input').first().click()
    await ir(p, 'disco')
    await capa(p, 'Dependencias de 14').press('Space')
    assert.match(await p.locator('.suma').innerText(), /1 elemento$/s)
    await cierra(p)
  }],
  ['duplicados: siempre queda uno, y retirar los demás', async () => {
    const p = await pagina(nav, s.url)
    await ir(p, 'copias')
    await p.getByRole('button', { name: 'Buscar duplicados' }).click()
    await p.getByRole('heading', { name: /Dejando una copia de cada, recuperarías/ }).waitFor()
    const grupos = p.locator('.grupo')
    const g = grupos.filter({ hasText: '3 copias' }).first()
    const c = g.getByRole('checkbox')
    await c.nth(0).check(); await c.nth(1).check()
    assert.equal(await c.nth(2).isDisabled(), true)
    await g.getByText('es la última').waitFor()
    await p.getByRole('button', { name: 'Marcar las que sobran' }).click()
    const n = await grupos.count()
    const marcadas = await p.locator('.grupo input:checked').count()
    assert.equal(await p.locator('.grupo input').count() - marcadas, n)
    await p.getByRole('button', { name: 'Revisar antes de mover' }).click()
    await p.getByText(/Se queda otra copia idéntica en/).first().waitFor()
    assert.equal(await p.locator('.revision .lista li').count(), marcadas)
    await p.getByRole('button', { name: 'Mover a la papelera' }).click()
    await p.getByText('Movido a la papelera').waitFor()
    await ir(p, 'copias')
    await p.getByText('No hay duplicados de ese tamaño').waitFor()
    await cierra(p)
  }],
  ['detener la búsqueda de duplicados enseña lo encontrado', async () => {
    const p = await pagina(nav, s.url, { percance: 'copias-lentas' })
    await ir(p, 'copias')
    await p.getByRole('button', { name: 'Buscar duplicados' }).click()
    await p.getByText('90 de 214 archivos').waitFor()
    await ir(p, 'proyectos'); await ir(p, 'copias')
    await p.getByRole('button', { name: 'Detener y ver lo encontrado' }).click()
    await p.getByText('puede haber más').waitFor()
    assert.equal(await p.locator('.grupo').count(), 1)
    await cierra(p)
  }],
  ['proyectos: estado de Git, coste y a la bandeja', async () => {
    const p = await pagina(nav, s.url)
    await ir(p, 'proyectos')
    await p.getByText('puede ser la única copia').first().waitFor()
    await p.getByText('Hay trabajo que no está en el servidor').first().waitFor()
    await p.getByLabel('Ordenar por').selectOption({ label: 'Nombre' })
    assert.equal(await p.locator('.proyecto h2').first().innerText(), 'api-reservas')
    await p.getByRole('button', { name: 'Añadir a la bandeja: api-reservas/node_modules' }).click()
    assert.equal(await p.locator('.bandeja li').count(), 1)
    await p.locator('.bandeja footer .principal').click()
    await p.getByRole('heading', { name: 'Revisa antes de mover' }).waitFor()
    await cierra(p)
  }],
  ['qué ha crecido: cambia de análisis y borra las anotaciones', async () => {
    const p = await pagina(nav, s.url)
    await ir(p, 'crecido')
    const titulo = p.getByRole('heading', { name: /^Ocupa .* más/ })
    const antes = await titulo.innerText()
    await p.getByLabel('Comparar con').selectOption({ index: 2 }); await espera(p, 200)
    assert.notEqual(await titulo.innerText(), antes)
    await p.getByText('Ya no está, o es pequeño').waitFor()
    await p.getByRole('button', { name: 'Borrar los análisis guardados' }).click()
    await p.getByRole('button', { name: 'Borrar las anotaciones' }).click()
    await p.getByText('Aún no hay con qué comparar').waitFor()
    await cierra(p)
  }],
  ['no volver a sugerir, y volver a sugerir', async () => {
    const p = await pagina(nav, s.url)
    await capa(p, 'Actualizaciones ya instaladas').click()
    await p.getByRole('button', { name: 'No volver a sugerir' }).click()
    await p.getByText('No lo sugiero porque así lo elegiste').waitFor()
    await p.getByRole('heading', { name: /9,9 GB/ }).waitFor()
    await ir(p, 'ignorados')
    await p.getByRole('button', { name: /^Volver a sugerir/ }).click()
    await p.getByText('No has ignorado nada').waitFor()
    await ir(p, 'disco')
    await p.getByRole('heading', { name: /14,2 GB/ }).waitFor()
    await cierra(p)
  }],
  ['informe: oculta las rutas por defecto y dice dónde queda', async () => {
    const p = await pagina(nav, s.url)
    await ir(p, 'informe')
    assert.equal(await p.getByRole('checkbox', { name: 'Ocultar mis rutas' }).isChecked(), true)
    await p.getByRole('radio', { name: /CSV/ }).check()
    await p.getByRole('button', { name: 'Guardar informe' }).click()
    await p.getByText('diskspace-informe-2026-12-20.csv').waitFor()
    await cierra(p)
  }],
  ['un resultado de hace horas lo avisa y ofrece repetir', async () => {
    const p = await pagina(nav, s.url, { percance: 'viejo', escena: '' })
    await p.locator('.eleccion li button').nth(1).click()
    await p.getByText('Este resultado es de').waitFor({ timeout: 9000 })
    await p.locator('.aviso').getByRole('button', { name: 'Analizar de nuevo' }).click()
    await p.getByRole('button', { name: 'Pausar' }).waitFor()
    await cierra(p)
  }],
  ['si el disco se desconecta no da nada por listo', async () => {
    const p = await pagina(nav, s.url, { percance: 'desconexion', escena: '' })
    await p.locator('.eleccion li button').nth(2).click()
    await p.getByText('El disco dejó de responder').waitFor({ timeout: 9000 })
    assert.equal(await p.locator('.desglose').getByText('Listo para retirar').count(), 0)
    await cierra(p)
  }],
  ['permisos denegados: dice cuántos, dónde y qué supone', async () => {
    const p = await pagina(nav, s.url, { escena: '' })
    await p.locator('.eleccion li button').nth(1).click()
    await p.getByText('Hay 12 ubicaciones que no pude leer').click({ timeout: 9000 })
    await p.getByText('9 por falta de permiso. Lo que las contiene queda protegido.').waitFor()
    await p.getByText('/var/lib/private').waitFor()
    await cierra(p)
  }],
  ['cambio de idioma en caliente en todas las secciones', async () => {
    const p = await pagina(nav, s.url)
    const TITULOS = { disco: /You can recover/, objetivo: /How much space do you need/, buscar: /Search the disk/, copias: /Duplicate files/, proyectos: /Programming projects/, crecido: /What has grown/, historial: /History/, ignorados: /What I do not suggest/, informe: /Save a report/ }
    for (const [a, titulo] of Object.entries(TITULOS)) {
      await ir(p, a)
      await p.getByRole('button', { name: 'Ajustes' }).click()
      await p.getByLabel('Idioma').selectOption('en')
      await p.getByRole('heading', { level: 1, name: titulo }).waitFor()
      assert.equal(await p.evaluate(() => document.documentElement.lang), 'en')
      await espera(p, 100)
      // El nombre del idioma y los datos del ejemplo no se traducen.
      const suelto = await p.locator('main').innerText()
      assert.doesNotMatch(suelto, /\b(Volver|Analizar|Guardar|Ninguno|Se queda|Tamaño|Ocupa|archivos|elementos|Decide tú)\b/, a)
      await p.getByLabel('Language').selectOption('es')
    }
    await cierra(p)
  }],
  ['ajustes: teclado, Escape y tamaño del texto', async () => {
    const p = await pagina(nav, s.url, { percance: 'ampliable' })
    await capa(p, 'Imágenes de Docker').click()
    const abre = p.getByRole('button', { name: 'Ajustes' })
    await abre.focus(); await p.keyboard.press('Enter')
    await p.getByRole('combobox', { name: 'Tema' }).selectOption('oscuro')
    assert.equal(await p.evaluate(() => document.documentElement.dataset.tema), 'oscuro')
    await p.getByLabel('Tamaño del texto').selectOption('150')
    const factor = () => p.evaluate(() => document.documentElement.dataset.ampliado)
    assert.equal(await factor(), '1.5')
    await p.keyboard.press('Escape')
    assert.equal(await p.locator('#ajustes').isVisible(), false)
    assert.equal(await p.locator('.ficha').count(), 1, 'Escape no cierra también la ficha')
    assert.equal(await abre.evaluate((x) => x === document.activeElement), true)
    await p.keyboard.press('Control++'); assert.equal(await factor(), '2')
    await p.keyboard.press('Control++'); assert.equal(await factor(), '2')
    await p.keyboard.press('Control+-'); assert.equal(await factor(), '1.5')
    await p.reload(); await p.waitForSelector('.titular'); assert.equal(await factor(), '1.5', 'se recuerda')
    await p.keyboard.press('Control+0'); assert.equal(await factor(), '1')
    await cierra(p)
  }],
  ['texto al 200 %: nada se pisa y todo se alcanza', async () => {
    for (const [ancho, alto] of [[640, 400], [450, 300]]) {
      const p = await pagina(nav, s.url, { ancho, alto })
      const bien = async (donde) => {
        const r = await p.evaluate(() => {
          const t = document.querySelector('.titular')?.getBoundingClientRect(), m = document.querySelector('.marco')?.getBoundingClientRect()
          const fuera = [...document.querySelectorAll('button, select, input, h1, h2, p')].filter((e) => {
            const b = e.getBoundingClientRect()
            return b.width > 1 && !e.closest('.marco') && (b.right > innerWidth + 1 || b.left < -1)
          }).map((e) => e.outerHTML.slice(0, 90))
          return { ancho: document.documentElement.scrollWidth - innerWidth, pisa: !!t && !!m && t.bottom > m.top + 1 && m.bottom > t.top + 1, fuera }
        })
        assert.deepEqual(r, { ancho: 0, pisa: false, fuera: [] }, `${donde} a ${ancho}`)
      }
      await bien('mapa')
      await capa(p, 'Imágenes de Docker').click(); await bien('ficha')
      await p.getByRole('button', { name: 'Añadir a la bandeja' }).click(); await p.keyboard.press('Escape'); await bien('bandeja')
      await p.locator('.bandeja').getByRole('button', { name: 'Quitar todo' }).click()
      for (const a of ['objetivo', 'buscar', 'copias', 'proyectos', 'crecido', 'historial', 'ignorados', 'informe']) { await ir(p, a); await bien(a) }
      await ir(p, 'disco'); await p.getByRole('button', { name: 'Lista', exact: true }).click(); await bien('lista')
      await p.getByRole('button', { name: 'Revisar la propuesta' }).click(); await p.waitForSelector('.revision'); await bien('plan')
      await p.getByRole('button', { name: 'Mover a la papelera' }).click(); await p.waitForSelector('.desenlace'); await bien('resultado')
      await p.getByRole('button', { name: 'Deshacer' }).click(); await p.getByText('Todo ha vuelto a su sitio').first().waitFor()
      await cierra(p)
    }
  }],
  ['el titular nunca pisa el mapa, a ningún tamaño', async () => {
    const pisa = (p) => p.evaluate(() => {
      const r = (e) => e.getBoundingClientRect()
      const partes = [...document.querySelectorAll('.titular :is(h1, .detalle, .desenlace, .desglose button, .acciones > *)')].map(r).filter((x) => x.width)
      return [...document.querySelectorAll('.capa')].flatMap((c) => [c, ...c.querySelectorAll('.rotulo .nombre, .rotulo .peso')].slice(c.querySelector('.rotulo') ? 1 : 0)).map(r)
        .some((c) => partes.some((x) => x.left < c.right - 1 && c.left < x.right - 1 && x.top < c.bottom - 1 && c.top < x.bottom - 1))
    })
    const mal = []
    await Promise.all([['es', null], ['en', 'parcial'], ['pseudo', 'parcial'], ['pseudo', null], ['es', 'actualizacion'], ['pseudo', 'actualizacion']].map(async ([idioma, percance]) => {
      const p = await pagina(nav, s.url, { idioma, percance })
      if (percance === 'actualizacion') await p.locator('.aviso summary').click()
      else if (percance) {
        await p.locator('.acciones .principal').click(); await p.locator('.orden .principal').click()
        await p.waitForSelector('.desenlace details')
      }
      for (const ancho of [900, 1000, 1119, 1280, 1366, 1440, 1700, 1920]) for (let alto = 600; alto <= 900; alto += 30) {
        await p.setViewportSize({ width: ancho, height: alto }); await espera(p, 60)
        // Al cambiar de tamaño el mapa tarda un instante en recolocarse: solo cuenta lo que queda así.
        let mira = 0
        while (await pisa(p) && ++mira < 6) await espera(p, 200)
        if (mira === 6) mal.push(`${idioma} ${percance ?? 'mapa'} ${ancho}×${alto}`)
      }
      await cierra(p)
    }))
    assert.deepEqual(mal, [])
  }],
  ['actualización: avisa, cuenta qué cambia y se puede dejar para luego', async () => {
    const p = await pagina(nav, s.url, { percance: 'actualizacion' })
    await p.locator('.aviso').getByText('Ya puedes instalar Diskspace 0.2.0').waitFor()
    assert.match(await p.locator('.aviso').innerText(), /Tienes la 0\.1\.0.*tendrás que volver a analizar/)
    await p.getByText('Qué cambia').click(); await p.getByText(/enlaces duros/).waitFor(); await p.getByText('Qué cambia').click()
    await p.getByRole('button', { name: 'Revisar la propuesta' }).click(); await p.waitForSelector('.revision')
    assert.equal(await p.locator('.aviso').count(), 0, 'al revisar una limpieza no interrumpe')
    await p.keyboard.press('Escape'); await p.locator('.aviso').waitFor()
    await p.getByRole('button', { name: 'Ahora no' }).click()
    assert.equal(await p.locator('.aviso').count(), 0)
    await p.reload(); await p.waitForSelector('.titular'); await espera(p, 400)
    assert.equal(await p.locator('.aviso').count(), 0, 'no vuelve a preguntar el mismo día')
    await cierra(p)
  }],
  ['actualización: una firma que no vale no se instala', async () => {
    const p = await pagina(nav, s.url, { percance: 'firma' })
    await p.getByRole('button', { name: 'Instalar y reiniciar' }).click()
    await p.getByText(/Descargando: .*\sde\s84\sMB/).waitFor()
    await p.locator('.aviso').getByText(/no lleva la firma de Diskspace y no lo he instalado/).waitFor()
    await p.getByRole('button', { name: 'Instalar y reiniciar' }).waitFor()
    await cierra(p)
  }],
  ['actualización: se apaga, se busca a mano y sin red no molesta', async () => {
    const p = await pagina(nav, s.url, { percance: 'sin-red' })
    await espera(p, 400)
    assert.equal(await p.locator('.aviso').count(), 0)
    await p.getByRole('button', { name: 'Ajustes' }).click()
    await p.getByLabel('Buscar versiones nuevas al abrir').uncheck()
    assert.equal(await p.evaluate(() => localStorage.getItem('actualizar')), 'no')
    await p.getByRole('button', { name: 'Buscar ahora' }).click()
    await p.getByText(/No he podido consultar/).waitFor()
    await cierra(p)
    const b = await pagina(nav, s.url, { percance: 'al-dia' })
    await b.getByRole('button', { name: 'Ajustes' }).click(); await b.getByRole('button', { name: 'Buscar ahora' }).click()
    await b.getByText('Tienes la última versión.').waitFor()
    await cierra(b)
  }],
  ['el foco nunca se pierde: ficha, lista, mover y deshacer', async () => {
    const p = await pagina(nav, s.url)
    const donde = () => p.evaluate(() => { const e = document.activeElement; return e === document.body ? 'PERDIDO' : (e.id || e.getAttribute('aria-label') || e.innerText || '').slice(0, 60) })
    const llega = async (r) => { let v; for (let i = 0; i < 60; i++) { v = await donde(); if (r.test(v)) return; await espera(p, 50) } assert.fail(`el foco está en «${v}», no en ${r}`) }
    await capa(p, 'Imágenes de Docker').focus(); await p.keyboard.press('i'); await espera(p)
    assert.equal(await donde(), 'ficha-nombre'); await p.keyboard.press('Escape'); await espera(p)
    assert.match(await donde(), /^Imágenes de Docker/)
    await p.keyboard.press('Control+l'); await p.getByRole('grid').focus(); await p.keyboard.press('ArrowDown'); await espera(p)
    assert.equal(await donde(), 'fila-1')
    await p.keyboard.press('i'); await espera(p); await p.keyboard.press('Escape'); await espera(p); assert.equal(await donde(), 'fila-1')
    await p.keyboard.press('End'); await espera(p, 300); assert.match(await donde(), /^fila-\d+$/)
    await p.locator('.caja').evaluate((c) => (c.scrollTop = 0)); await espera(p, 300); assert.notEqual(await donde(), 'PERDIDO')
    await p.keyboard.press('Control+l'); await p.getByRole('button', { name: 'Revisar la propuesta' }).focus(); await p.keyboard.press('Enter'); await p.waitForSelector('.revision'); await espera(p)
    assert.match(await donde(), /revision-titulo/)
    await p.getByRole('button', { name: 'Mover a la papelera' }).focus(); await p.keyboard.press('Enter'); await llega(/trabajo-titulo|Movido/)
    await p.waitForSelector('.desenlace .botones'); await llega(/Movido a la papelera/)
    await p.getByRole('button', { name: 'Deshacer' }).focus(); await p.keyboard.press('Enter'); await p.locator('#aviso', { hasText: 'Todo ha vuelto' }).waitFor(); await llega(/Puedes recuperar/)
    await cierra(p)
  }],
  ['de abrir la app a deshacer, solo con el teclado', async () => {
    const p = await pagina(nav, s.url, { escena: '' })
    const hasta = async (texto) => {
      for (let i = 0; i < 90; i++) {
        if (texto.test(await p.evaluate(() => document.activeElement === document.body ? '' : (document.activeElement?.getAttribute('aria-label') ?? document.activeElement?.innerText ?? '')))) return
        await p.keyboard.press('Tab')
      }
      throw new Error(`no llego a ${texto} con el teclado`)
    }
    await hasta(/Volumen completo|Disco del sistema/); await p.keyboard.press('Enter')
    await p.getByRole('button', { name: 'Necesito una cantidad concreta' }).waitFor({ timeout: 9000 })
    await hasta(/^Reunir espacio$/); await p.keyboard.press('Enter')
    await p.getByRole('heading', { name: /^Reúno/ }).waitFor()
    await hasta(/^Revisar antes de mover$/); await p.keyboard.press('Enter')
    await p.getByRole('heading', { name: 'Revisa antes de mover' }).waitFor()
    await hasta(/^Mover a la papelera$/); await p.keyboard.press('Enter')
    await p.getByText('Movido a la papelera').waitFor()
    await hasta(/^Deshacer$/); await p.keyboard.press('Enter')
    await p.getByText('Movido a la papelera').waitFor({ state: 'detached' })
    await hasta(/^Duplicados$/); await p.keyboard.press('Enter')
    await hasta(/^Buscar duplicados$/); await p.keyboard.press('Enter')
    await p.getByRole('heading', { name: /Dejando una copia/ }).waitFor()
    while (!(await p.evaluate(() => document.activeElement?.matches('.grupo input')))) await p.keyboard.press('Tab')
    await p.keyboard.press('Space')
    await hasta(/^Revisar antes de mover$/); await p.keyboard.press('Enter')
    await p.getByText(/Se queda otra copia/).waitFor()
    await p.keyboard.press('Escape')
    await p.getByRole('heading', { name: 'Archivos duplicados' }).waitFor()
    assert.equal(await p.locator('.grupo input:checked').count(), 1, 'lo marcado se conserva al volver')
    await cierra(p)
  }],
]
for (const tema of ['claro', 'oscuro']) for (const pantalla of ['mapa', 'abierta', 'ficha', 'bandeja', 'lista', 'leyenda', 'eleccion', 'leyendo', 'revision', 'moviendo', 'parcial', 'historial', 'aviso', 'objetivo', 'buscar', 'copias', 'comparando', 'proyectos', 'crecido', 'ignorados', 'informe', 'actualizacion', 'version'])
  PRUEBAS.push([`axe WCAG 2.2 AA: ${pantalla}, ${tema}`, async () => {
    const p = await pagina(nav, s.url, { tema, vista: pantalla === 'lista' ? 'lista' : 'mapa', leyenda: pantalla === 'leyenda', escena: pantalla === 'eleccion' ? '' : pantalla === 'leyendo' ? 'quieta' : null, percance: { actualizacion: 'actualizacion', version: 'al-dia', revision: 'pegas', comparando: 'copias-lentas', moviendo: 'lenta', parcial: 'parcial', historial: 'cierre', aviso: 'cierre' }[pantalla] })
    if (['revision', 'moviendo', 'parcial'].includes(pantalla)) await proponer(p)
    if (pantalla === 'revision') await p.locator('.siempre summary').click()
    if (['moviendo', 'parcial'].includes(pantalla)) { await p.getByRole('button', { name: 'Mover a la papelera' }).click(); await espera(p, 900) }
    if (['objetivo', 'buscar', 'copias', 'proyectos', 'crecido', 'ignorados', 'informe'].includes(pantalla)) {
      if (pantalla === 'ignorados') { await capa(p, 'Dependencias de 14').click(); await p.getByRole('button', { name: 'No volver a sugerir' }).click() }
      await ir(p, pantalla)
      if (pantalla === 'copias') { await p.getByRole('button', { name: 'Buscar duplicados' }).click(); await p.getByRole('button', { name: 'Marcar las que sobran' }).click() }
      await espera(p, 400)
    }
    if (pantalla === 'comparando') { await ir(p, 'copias'); await p.getByRole('button', { name: 'Buscar duplicados' }).click(); await p.getByText('90 de 214').waitFor() }
    if (pantalla === 'historial') { await p.getByRole('button', { name: 'Ver el historial' }).click(); await p.locator('.pruebas summary').first().click() }
    if (pantalla === 'actualizacion') await p.locator('.aviso summary').click()
    if (pantalla === 'version') { await p.getByRole('button', { name: 'Ajustes' }).click(); await p.getByRole('button', { name: 'Buscar ahora' }).click() }
    if (pantalla === 'leyendo') { await p.locator('.eleccion li button').first().click(); await espera(p, 2600) }
    if (pantalla === 'abierta') await capa(p, 'Dependencias de 14').dblclick()
    if (pantalla === 'ficha') await capa(p, 'Dependencias de 14').click()
    if (pantalla === 'bandeja') await capa(p, 'Dependencias de 14').press('Space')
    await espera(p)
    await p.evaluate(axe)
    const r = await p.evaluate(() => window.axe.run(document, { runOnly: ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa'] }))
    assert.deepEqual(r.violations.map((v) => `${v.id}: ${v.nodes.length} × ${v.nodes[0].html.slice(0, 120)} ${v.nodes[0].failureSummary?.slice(0, 200)}`), [])
    await cierra(p)
  }])

// `PARTE=1/2` hace solo la mitad, para repartir el trabajo entre procesos.
const [parte, partes] = (process.env.PARTE ?? '1/1').split('/').map(Number)
const cola = PRUEBAS.filter(([n]) => n.includes(process.argv[2] ?? '')).filter((_, i) => i % partes === parte - 1)
await Promise.all(Array.from({ length: 4 }, async () => { for (let x; (x = cola.shift()); ) await prueba(...x) }))

// La fluidez se mide a solas para que otras pruebas no la alteren.
if (!process.argv[2] && partes === 1 || process.argv[2] === 'fluidez') await prueba('fluidez con 1.000.000 de archivos agregados', async () => {
  const p = await pagina(nav, s.url, { reducido: false })
  const medir = (accion, ms) => p.evaluate(async ([a, ms]) => {
    const t = []
    let sigue = true
    const f = (x) => { t.push(x); if (sigue) requestAnimationFrame(f) }
    requestAnimationFrame(f)
    const largas = []
    const o = new PerformanceObserver((l) => largas.push(...l.getEntries().map((e) => e.duration)))
    o.observe({ entryTypes: ['longtask'] })
    const boton = (txt) => [...document.querySelectorAll('button')].find((b) => (b.getAttribute('aria-label') ?? b.innerText).startsWith(txt))
    if (a === 'abrir') boton('Dependencias de 14').dispatchEvent(new MouseEvent('dblclick', { bubbles: true }))
    if (a === 'volver') boton('Volver').click()
    if (a === 'propuesta') boton('Revisar').click()
    if (a === 'asentar') boton('Mover a la').click()
    if (a === 'lista') {
      boton('Lista').click()
      await new Promise((r) => setTimeout(r, 100))
      const c = document.querySelector('.caja')
      for (let i = 0; i < 40; i++) { c.scrollTop += 37; await new Promise(requestAnimationFrame) }
    }
    await new Promise((r) => setTimeout(r, ms))
    sigue = false
    o.disconnect()
    const d = t.slice(1).map((x, i) => x - t[i]).sort((x, y) => x - y)
    return { accion: a, p95: d[Math.floor(d.length * 0.95)], peor: d.at(-1), largas: largas.length, tarea: Math.max(0, ...largas) }
  }, [accion, ms])
  const r = []
  for (const [a, ms] of [['abrir', 600], ['volver', 600], ['propuesta', 300], ['asentar', 1900], ['lista', 100]]) r.push(await medir(a, ms))
  for (const x of r) rapido(x.peor < 100, `${x.accion} bloquea ${x.peor.toFixed(0)} ms`)
  await cierra(p)
  return r.map((x) => `${x.accion}: p95 ${x.p95.toFixed(1)}, peor ${x.peor.toFixed(1)} ms`).join('; ')
})
await nav.close()
s.cerrar()
process.exit(mal ? 1 : 0)
