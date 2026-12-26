import { readFileSync } from 'node:fs'
import { expect, test } from 'vitest'
import { CAPAS, TOTAL, VEREDICTOS, buscarCapa, edad, miles, reunir, suma, tamano } from '../src/datos/disco'
import { CANDIDATOS, PRUEBAS, minimo, peor } from '../src/datos/evidencias'
import { datos } from '../src/datos/indice'
import { ORDENES } from '../src/datos/ordenes'
import { mapa, repartir, columna, reunion, veredictos } from '../src/motor/escenas'

test('el disco de ejemplo cuadra con el de la app', () => {
  expect(CAPAS).toHaveLength(40)
  expect(CAPAS.reduce((n, c) => n + c.archivos, 0)).toBe(1_000_000)
  const de = (v: string) => tamano(suma(CAPAS.filter((c) => c.veredicto === v)))
  expect(VEREDICTOS.map(de)).toEqual(['14,2 GB', '175 GB', '108 GB', '52,3 GB', '70,6 GB'])
  expect(Math.round(TOTAL)).toBe(420)
})
test('reunir espacio nunca propone lo personal, llega si puede y no le sobra ninguna pieza', () => {
  const maximo = suma(CAPAS.filter((c) => c.veredicto === 'listo' || c.veredicto === 'regenerable'))
  for (let n = 1; n <= 200; n++) {
    const v = reunir(n)
    expect(v.every((c) => c.veredicto === 'listo' || c.veredicto === 'regenerable')).toBe(true)
    if (n <= maximo) {
      expect(suma(v)).toBeGreaterThanOrEqual(n - 1e-9)
      for (const c of v) expect(suma(v) - c.gb).toBeLessThan(n)
    } else expect(suma(v)).toBeCloseTo(maximo)
  }
})
test('reunir da lo mismo que el programa real en la salida grabada', () => {
  // `plan --free 1GB`: piezas de la carpeta inventada, en MB.
  const pieza = (id: number, veredicto: 'listo' | 'regenerable', gb: number, coste: 1 | 2) => ({ ...CAPAS[0]!, id, veredicto, gb, coste })
  const v = reunir(1, [pieza(0, 'listo', 0.398, 1), pieza(1, 'listo', 0.22, 1), pieza(2, 'regenerable', 0.189, 1), pieza(3, 'regenerable', 0.189, 1), pieza(4, 'regenerable', 0.189, 1), pieza(5, 'regenerable', 0.44, 2), pieza(6, 'regenerable', 0.44, 2)])
  expect(v.map((x) => x.id).sort()).toEqual([0, 1, 2, 3, 4])
  expect(datos.terminal.find((t) => t.orden.includes('--free'))!.salida).toContain('Reúno 1,19 GB')
})
test('los veredictos del tamiz salen del motor', () => {
  const final = CANDIDATOS.map((c) => PRUEBAS.reduce((v, p) => peor(v, minimo(p.id, c.resultados[p.id] ?? null)), c.regla ?? 'decide-tu'))
  expect(final).toEqual(['listo', 'en-uso', 'protegido', 'decide-tu', 'decide-tu', 'en-uso'])
})
test('el manual documenta exactamente las opciones del programa', () => {
  const ayuda = readFileSync(new URL('../fuentes/ayuda.txt', import.meta.url), 'utf8').split(/^§ /m).slice(1)
  expect(ayuda.map((a) => a.split('\n')[0])).toHaveLength(ORDENES.length)
  for (const a of ayuda) {
    const nombre = a.split('\n')[0]!.trim()
    const o = ORDENES.find((x) => x.nombre === nombre)!
    expect(o, nombre).toBeDefined()
    const reales = [...a.matchAll(/^\s+(?:-\w, )?(--[a-z-]+)(?: <([^>]+)>)?/gm)].filter((m) => m[1] !== '--help')
    expect(o.opciones.map((x) => `${x.marca} ${x.valor ?? ''}`).sort(), nombre).toEqual(reales.map((m) => `${m[1]} ${m[2] ?? ''}`).sort())
    for (const x of o.opciones) if (x.defecto) expect(a).toContain(`[default: ${x.defecto}]`)
    expect(!!o.argumento, nombre).toBe(/^Arguments:/m.test(a))
    if (o.argumento) expect(a).toContain(o.argumento.obligatorio ? `<${o.argumento.nombre}>` : `[${o.argumento.nombre}]`)
  }
})
test('todas las reglas tienen textos completos y ningún hueco sin rellenar', () => {
  expect(datos.reglas.length).toBeGreaterThan(80)
  for (const r of datos.reglas) for (const t of [r.nombre, r.que, r.siBorro, r.recuperar, r.quien]) { expect(t, r.id).not.toBe(''); expect(t, r.id).not.toMatch(/[{}]|undefined/) }
})
test('las escenas colocan las cuarenta capas con medidas válidas en cualquier tamaño', () => {
  for (const [W, H] of [[320, 568], [390, 844], [1280, 720], [2560, 1440]] as const) for (const p of [0, 0.5, 1]) {
    const base = { r: { x: 20, y: 60, w: W * 0.5, h: H * 0.6 }, p, W, H, t: 1 }
    const v = [columna({ ...base, q: undefined }), veredictos({ ...base, q: { elegido: 'listo' } }), mapa({ ...base, q: { lectura: 'profundidad', pulso: 0 } }), reunion({ ...base, q: { elegidas: reunir(20).map((c) => c.id), meta: 20, estado: 'movido' } })]
    for (const q of v) { expect(q.piezas).toHaveLength(40); for (const m of q.piezas) { expect(Number.isFinite(m.cx + m.y + m.w + m.h)).toBe(true); expect(m.h).toBeGreaterThan(0) } }
  }
})
test('repartir conserva la altura total', () => {
  for (const alto of [200, 700]) expect(repartir(CAPAS, alto, 2).reduce((a, b) => a + b)).toBeCloseTo(alto)
})
test('formatos', () => {
  expect([tamano(14.2), tamano(33), tamano(135.6), tamano(0.3), tamano(0.0001)]).toEqual(['14,2 GB', '33 GB', '136 GB', '300 MB', '100 KB'])
  expect(miles(1_000_000)).toBe('1.000.000')
  expect([edad(1), edad(9), edad(240), edad(400)]).toEqual(['hoy', 'hace 9 días', 'hace 8 meses', 'hace 1 año'])
  expect(buscarCapa('Órbita Cero').gb).toBe(33.1)
})
