import { describe, expect, it } from 'vitest'
import { toca } from '../src/lib/actualizacion.svelte'
import { RAIZ } from '../src/lib/datos/fuente'
import { AHORA } from '../src/lib/datos/simulador'
import { Simulador } from '../src/lib/datos/simulador-producto'
import { elegida, poner, trozos, valorDe } from '../src/lib/filtros'
import { edad, mostrable, tamano } from '../src/lib/formato'
import { escenaSuperficie, horizontes, MINIMO, repartir, type Contenido } from '../src/lib/mapa/geometria'

const q = { orden: 'enDisco' as const, desc: true, desde: 0, cuantos: 80 }
async function contenido(s: Simulador, id: number, bytes: number, elementos: number): Promise<Contenido> {
  const p = await s.hijos(id, q)
  return { bytes, elementos, hijos: p.total, mayores: p.capas }
}

const nada = () => {}
async function retirar(s: Simulador, ids: number[]) {
  const p = await s.planificar(ids)
  return s.ejecutar(p.id, 'papelera', p.elementos.map((e) => e.id), false, nada)
}

describe('simulador', () => {
  it('suma un millón exacto de archivos y 14,2 GB listos', async () => {
    const s = new Simulador()
    expect((await s.zonas()).reduce((t, { zona: z }) => t + z.elementos, 0)).toBe(1_000_000)
    expect((await s.propuesta()).reduce((t, c) => t + c.recuperable, 0)).toBe(14.2e9)
  })
  it('las cifras del disco cuadran', async () => {
    const s = new Simulador()
    const d = (await s.disco())!
    const usado = (await s.zonas()).reduce((t, { zona: z }) => t + z.enDisco, 0)
    expect(usado + d.libre + d.noAccesible).toBe(d.total)
  })
  it('pagina sin repetir ni saltar archivos en cualquier orden, también con huecos', async () => {
    const s = new Simulador()
    const grupo = (await s.hijos(RAIZ, q)).capas.find((c) => c.nombre.en === 'Browser cache')!
    const quitar = (await s.hijos(grupo.id, { ...q, desde: 5, cuantos: 40 })).capas.map((c) => c.id)
    await retirar(s, quitar)
    for (const orden of ['enDisco', 'fecha', 'nombre'] as const)
      for (const desc of [true, false]) {
        const { total, capas } = await s.hijos(grupo.id, { orden, desc, desde: 0, cuantos: 1e6 })
        expect(total).toBe(grupo.elementos - 40)
        expect(new Set(capas.map((c) => c.id)).size).toBe(total)
        expect(capas.some((c) => quitar.includes(c.id))).toBe(false)
        const v = capas.map((c) => (orden === 'nombre' ? c.nombre.es : c[orden]))
        expect(v.every((x, i) => !i || (desc ? v[i - 1]! >= x : v[i - 1]! <= x))).toBe(true)
      }
  })
  it('deshacer devuelve el estado original', async () => {
    const s = new Simulador()
    const antes = await s.zonas()
    const { libre } = (await s.disco())!
    const o = await retirar(s, (await s.propuesta()).map((c) => c.id))
    expect((await s.propuesta()).length).toBe(0)
    // Mover a la papelera no libera espacio.
    expect((await s.disco())!.libre).toBe(libre)
    await s.restaurar(o.elementos.map((e) => e.id), false, nada)
    expect(await s.zonas()).toEqual(antes)
  })
})

describe('geometría', () => {
  it('conserva bytes y elementos: el sedimento recoge el resto', async () => {
    const s = new Simulador()
    for (const { zona: z } of await s.zonas())
      for (const alto of [40, 200, 620]) {
        const ts = repartir(await contenido(s, z.id, z.enDisco, z.elementos), alto)
        expect(ts.reduce((t, x) => t + x.bytes, 0)).toBe(z.enDisco)
        expect(ts.reduce((t, x) => t + x.elementos, 0)).toBe(z.elementos)
        expect(Math.min(...ts.map((x) => x.largo))).toBeGreaterThanOrEqual(MINIMO - 1e-6)
        expect(ts.reduce((t, x) => t + x.largo, 0)).toBeLessThanOrEqual(Math.max(alto, ts.length * MINIMO) + 1e-6)
      }
  })
  it('las capas quedan de reciente a antigua y los horizontes no retroceden', async () => {
    const s = new Simulador()
    for (const { zona: z } of await s.zonas()) {
      const ts = repartir(await contenido(s, z.id, z.enDisco, z.elementos), 600)
      const f = ts.filter((t) => t.capa).map((t) => t.capa!.fecha)
      expect(f).toEqual(f.toSorted((a, b) => b - a))
      const h = horizontes(ts, AHORA)
      expect(h).toEqual(h.toSorted((a, b) => a - b))
    }
  })
  it('ningún testigo invade el titular', async () => {
    for (const nombre of ['normal', 'gigante', 'extremo', 'nombres'] as const) {
      const s = new Simulador(nombre)
      const zonas = await Promise.all((await s.zonas()).map(async ({ zona: z }) => ({ zona: z, contenido: await contenido(s, z.id, z.enDisco, z.elementos) })))
      const m = { ancho: 1200, alto: 800, titular: { x: 500, alto: 220 } }
      const e = escenaSuperficie(zonas, m, AHORA)
      for (const t of e.testigos) if (t.x + t.w > 488) expect(t.techo).toBeGreaterThanOrEqual(26 + 220 - MINIMO * 6)
    }
  })
})

describe('formato', () => {
  it('de 0 B a 20 TB', () => {
    expect([0, 999, 4000, 210e6, 14.2e9, 999.96e9, 20e12].map((b) => tamano(b, 'es').replace('\u00A0', ' '))).toEqual(['0 B', '999 B', '4 kB', '210 MB', '14,2 GB', '1 TB', '20 TB'])
  })
  it('neutraliza nombres engañosos', () => {
    expect(mostrable('factura\u202Efdp.exe')).toBe('factura⟨202E⟩fdp.exe')
    expect(mostrable('a\nb')).toBe('a⟨000A⟩b')
  })
  it('edades', () => expect(edad(AHORA - 400 * 864e5, AHORA, 'es')).toMatch(/año/))
})

describe('filtros', () => {
  it('escribe, cambia y quita sin tocar lo demás', () => {
    let s = 'boda "mis cosas"'
    s = poner(s, 'tipo', 'video', false)
    expect(s).toBe('boda "mis cosas" tipo:video')
    s = poner(s, 'ruta', 'Mis fotos', false)
    expect(s).toBe('boda "mis cosas" tipo:video en:"Mis fotos"')
    expect(valorDe(s, 'ruta')).toBe('Mis fotos')
    s = poner(s, 'tipo', 'photo', true)
    expect(s).toBe('boda "mis cosas" type:photo en:"Mis fotos"')
    expect(poner(poner(s, 'tipo', '', true), 'ruta', '', false)).toBe('boda "mis cosas"')
  })
  it('un filtro repetido queda en uno y lo entrecomillado no es un filtro', () => {
    expect(poner('tamaño:>1GB hola tamaño:<3GB', 'tamano', '>10MB', false)).toBe('tamaño:>10MB hola')
    expect(valorDe('"tipo:video"', 'tipo')).toBe('')
    expect(trozos('a «b c» d').map((t) => t.texto)).toEqual(['a', 'b c', 'd'])
    expect([elegida('tipo', 'Photo'), elegida('tamano', '>2GB')]).toEqual([1, -1])
  })
})

describe('producto simulado', () => {
  const b = (texto: string) => ({ texto, orden: 'enDisco' as const, desc: true, desde: 0, cuantos: 500 })
  it('reúne lo pedido sin nada personal y sin nada de más', async () => {
    const s = new Simulador()
    for (const gb of [1, 5, 14, 20, 60, 150]) {
      const r = await s.reunir(gb * 1e9)
      expect(r.reunido).toBe(r.elegidos.reduce((t, e) => t + e.capa.recuperable, 0))
      expect(r.reunido).toBeGreaterThanOrEqual(r.objetivo)
      expect(r.elegidos.every((e) => e.capa.veredicto === 'listo' || e.capa.veredicto === 'regenerable')).toBe(true)
    }
    const todo = await s.reunir(5e12)
    expect(todo.reunido).toBeLessThan(todo.objetivo)
  })
  it('lo ignorado no se propone ni entra con su grupo', async () => {
    const s = new Simulador()
    const [x] = await s.propuesta()
    await s.ignorar(x!.id)
    expect((await s.propuesta()).some((c) => c.id === x!.id)).toBe(false)
    expect((await s.reunir(5e12)).elegidos.some((e) => e.capa.id === x!.id)).toBe(false)
    await s.noIgnorar(x!.id)
    expect((await s.propuesta())[0]).toEqual(x)
  })
  it('busca con el lenguaje de filtros y cuenta lo que no entiende', async () => {
    const s = new Simulador()
    const r = await s.buscar(b('tipo:video tamaño:>0,1GB edad:>6m color:rojo'))
    expect(r.dudas).toEqual(['color:rojo'])
    expect(r.total).toBeGreaterThan(0)
    expect(r.hallazgos.every(({ capa: c }) => c.categoria === 'video' && c.enDisco > 1e8)).toBe(true)
    expect((await s.buscar(b('nadasellamaasi'))).total).toBe(0)
  })
  it('de cada grupo de copias queda una, y la comparación cuadra', async () => {
    const s = new Simulador()
    const c = await s.buscarCopias(1e6, nada)
    expect(c.grupos.length).toBeGreaterThan(2)
    for (const g of c.grupos) expect(new Set(g.copias.map((x) => x.capa.enDisco))).toEqual(new Set([g.bytes]))
    await expect(s.planificarCopias(c.grupos[0]!.copias.map((x) => x.capa.id))).rejects.toMatchObject({ motivo: 'sin-copia' })
    for (const f of await s.fotos()) {
      const k = await s.comparar(f.id)
      expect(k.cambios.reduce((t, x) => t + x.diferencia, k.resto)).toBe(k.enDisco - f.enDisco)
    }
  })
})

describe('actualizaciones', () => {
  it('pregunta una vez al día, y nunca si está apagado', () => {
    const h = 3_600_000
    expect(toca(true, 0, 1e12)).toBe(true)
    expect(toca(true, 1e12, 1e12 + 23 * h)).toBe(false)
    expect(toca(true, 1e12, 1e12 + 25 * h)).toBe(true)
    // Un reloj que se atrasó no la deja apagada para siempre.
    expect(toca(true, 1e12, 1e12 - h)).toBe(true)
    expect(toca(false, 0, 1e12)).toBe(false)
  })
})
