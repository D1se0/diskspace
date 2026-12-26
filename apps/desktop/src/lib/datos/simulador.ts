import type { AvanceOperacion } from '../contrato/AvanceOperacion'
import type { Capa } from '../contrato/Capa'
import type { Disco } from '../contrato/Disco'
import type { ElementoHistorial } from '../contrato/ElementoHistorial'
import type { ElementoPlan } from '../contrato/ElementoPlan'
import type { EstadoRegistro } from '../contrato/EstadoRegistro'
import type { Evidencia } from '../contrato/Evidencia'
import type { Ficha } from '../contrato/Ficha'
import type { Liberacion } from '../contrato/Liberacion'
import type { ModoLimpieza } from '../contrato/ModoLimpieza'
import type { MotivoLimpieza } from '../contrato/MotivoLimpieza'
import type { Operacion } from '../contrato/Operacion'
import type { Parcial } from '../contrato/Parcial'
import type { Plan } from '../contrato/Plan'
import type { Rechazo } from '../contrato/Rechazo'
import type { Resumen } from '../contrato/Resumen'
import type { Ubicacion } from '../contrato/Ubicacion'
import type { Veredicto } from '../contrato/Veredicto'
import type { ZonaVista } from '../contrato/ZonaVista'
import { conjunto, type NombreConjunto, type Semilla } from './conjuntos'
import { RAIZ, type Consulta, type Pagina } from './fuente'
import { FICHAS } from './textos-ficha'

const DIA = 86_400_000
/** Instante fijo: las capturas y pruebas deben salir siempre iguales. */
export const AHORA = Date.UTC(2026, 11, 20, 10, 0, 0)

export interface Nodo {
  capa: Capa
  semilla: Semilla | null
  ruta: string
  hijos: number[]
  /** Los archivos no se guardan: se calculan a partir de su posición. */
  baseArchivos: number
  archivos: number
  bytesArchivos: number
}

const mcd = (a: number, b: number): number => (b ? mcd(b, a % b) : a)
function coprimo(n: number, desde: number): number {
  let a = Math.max(1, Math.floor(n * desde) | 1)
  while (mcd(a, n) !== 1) a++
  return a
}
function inverso(a: number, n: number): number {
  let [r0, r1, x0, x1] = [n, a % n, 0, 1]
  while (r1 > 0) {
    const q = Math.floor(r0 / r1)
    ;[r0, r1, x0, x1] = [r1, r0 - q * r1, x1, x0 - q * x1]
  }
  return ((x0 % n) + n) % n
}

/** Fallos que se pueden provocar. */
export const PERCANCES = ['pegas', 'abierto', 'no-cabe', 'parcial', 'lenta', 'ocupado', 'lleno', 'cierre', 'sin-registro', 'viejo', 'desconexion', 'primera-vez', 'copias-lentas', 'ampliable', 'actualizacion', 'al-dia', 'sin-red', 'firma'] as const
export type Percance = (typeof PERCANCES)[number]

/** Un archivo con el mismo contenido que su vecino por tamaño. */
interface Gemelo { grupo: number; bytes: number; nombre: string; carpeta: string }

/** Disco de ejemplo determinista, con hasta un millón de archivos. */
export class SimuladorDisco {
  readonly simulada = true
  private pausada = false
  private detenida = false
  /** Con una lectura a medias nada está listo. */
  protected aMedias = false
  private hayResultado: boolean
  protected nodos = new Map<number, Nodo>()
  protected zonaIds: number[] = []
  /** Capas que ya no están en su sitio. */
  protected retirados = new Set<number>()
  protected planes = new Map<number, Plan>()
  private operaciones: Operacion[] = []
  /** Capa de cada elemento de un plan. */
  protected capaDe = new Map<number, number>()
  private parada = false
  protected gemelos = new Map<number, Gemelo>()
  /** Capas que no se sugieren, con el momento en que se pidió. */
  protected callados = new Map<number, number>()
  /** Capas en las que se ha quitado el bloqueo. */
  protected liberados = new Set<number>()
  private bases: number[] = []
  protected def

  /** `escena` parte de cero, `quieta` detiene el análisis a la mitad y `percance` provoca un fallo: para pruebas y capturas. */
  constructor(nombre: NombreConjunto = 'normal', escena = false, private quieta = false, protected percance: Percance | null = null) {
    this.hayResultado = !escena
    this.def = conjunto(nombre)
    let id = 1
    const pendientes: Nodo[] = []
    const nuevo = (capa: Omit<Capa, 'id'>, semilla: Semilla | null, ruta: string): Nodo => {
      const nodo: Nodo = { capa: { id: id++, ...capa }, semilla, ruta, hijos: [], baseArchivos: 0, archivos: 0, bytesArchivos: 0 }
      this.nodos.set(nodo.capa.id, nodo)
      return nodo
    }
    for (const z of this.def.zonas) {
      const zona = nuevo({
        padre: null, zona: z.zona, nombre: { es: z.zona, en: z.zona }, categoria: 'desconocido', veredicto: 'listo',
        enDisco: 0, logico: 0, recuperable: 0, recuperableEsMaximo: false, elementos: 0, fecha: AHORA,
        origenFecha: 'modificacion', sinComprobar: false, hijos: 0, ignorada: false }, null, '')
      this.zonaIds.push(zona.capa.id)
      for (const m of z.capas) {
        const base = {
          zona: z.zona, categoria: m.categoria, veredicto: m.veredicto, recuperableEsMaximo: !!m.maximo,
          origenFecha: 'modificacion' as const, sinComprobar: !!m.dudosa, ignorada: false }
        const n = nuevo({ ...base, padre: zona.capa.id, nombre: m.nombre, enDisco: m.bytes, logico: Math.round(m.bytes * 0.98),
          recuperable: m.bytes, elementos: m.archivos, fecha: AHORA - m.dias * DIA, hijos: 0 }, m, m.ruta)
        zona.hijos.push(n.capa.id)
        const nombres = m.hijos ?? []
        const pesos = nombres.map((_, i) => 1 / (i + 1.6))
        const suma = pesos.reduce((a, b) => a + b, 0)
        let [bytes, archivos] = [m.bytes, m.archivos]
        nombres.forEach((nombre, i) => {
          const ultimo = i === nombres.length - 1
          const b = ultimo ? bytes : Math.round((m.bytes * pesos[i]!) / suma)
          const a = ultimo ? archivos : Math.max(1, Math.round((m.archivos * pesos[i]!) / suma))
          bytes -= b
          archivos -= a
          const dias = m.dias * (0.35 + ((i * 0.618) % 1) * 1.9)
          const h = nuevo({ ...base, sinComprobar: !!m.dudosa && i % 4 === 1, padre: n.capa.id, nombre: { es: nombre, en: nombre }, enDisco: b, logico: Math.round(b * 0.98),
            recuperable: b, elementos: a, fecha: AHORA - Math.round(dias) * DIA, hijos: a }, m,
            m.ruta.includes('*') ? m.ruta.replace('*', nombre) : `${m.ruta}/${nombre}`)
          n.hijos.push(h.capa.id)
          pendientes.push(h)
        })
        n.capa.hijos = nombres.length || (m.archivos > 1 ? m.archivos : 0)
        if (!nombres.length && m.archivos > 1) pendientes.push(n)
      }
    }
    for (const n of pendientes) {
      n.baseArchivos = id
      n.archivos = n.capa.elementos
      n.bytesArchivos = n.capa.enDisco
      this.bases.push(n.capa.id)
      id += n.archivos
    }
    // Copias: archivos vecinos por tamaño que pasan a medir lo mismo.
    const COPIAS: [string, number, number, string][] = [['Vídeos descargados', 2, 2, 'Copia del móvil'], ['Vídeos descargados', 9, 3, 'Copia del móvil'], ['Archivos comprimidos', 4, 2, 'Entregas'], ['Documentos descargados', 1, 2, 'Facturas']]
    for (const [nombre, r, veces, carpeta] of COPIAS) {
      const n = [...this.nodos.values()].find((x) => x.capa.nombre.es === nombre)
      if (!n || n.archivos < r + veces || n.bytesArchivos < 1e9) continue
      const v = Array.from({ length: veces }, (_, i) => this.archivo(n, r + i))
      const bytes = Math.floor(v.reduce((t, c) => t + c.enDisco, 0) / veces)
      const [tronco, ext] = v[0]!.nombre.es.split('.')
      v.forEach((c, i) => this.gemelos.set(c.id, { grupo: v[0]!.id, bytes, nombre: i ? `${tronco} (${i}).${ext}` : v[0]!.nombre.es, carpeta: i === 1 ? `/${carpeta}` : '' }))
    }
  }

  private libre(id: number | null): boolean {
    return id !== null && (this.liberados.has(id) || this.libre(this.nodos.get(id)?.capa.padre ?? null))
  }

  protected juicio(v: Veredicto, id: number | null = null): Veredicto {
    if (v === 'en-uso' && this.libre(id)) return 'decide-tu'
    return this.aMedias && v === 'listo' ? 'regenerable' : v
  }

  protected retirado(id: number): boolean {
    return this.retirados.has(id)
  }

  protected duenoDe(id: number): Nodo {
    let [a, b] = [0, this.bases.length - 1]
    while (a < b) {
      const m = (a + b + 1) >> 1
      if (this.nodos.get(this.bases[m]!)!.baseArchivos <= id) a = m
      else b = m - 1
    }
    return this.nodos.get(this.bases[a]!)!
  }

  /** Archivo en la posición `r` por tamaño, de mayor a menor. */
  protected archivo(n: Nodo, r: number): Capa {
    const N = n.archivos
    const k = 6
    const c = n.bytesArchivos / Math.log((N + k) / k)
    const g = this.gemelos.get(n.baseArchivos + r)
    const bytes = g?.bytes ?? Math.floor(c * Math.log((r + 1 + k) / (r + k)))
    const orden = (r * coprimo(N, 0.618)) % N
    const nombre = g?.nombre ?? n.semilla!.patron.replace('#', String(((r * coprimo(N, 0.382)) % N) + 1).padStart(String(N).length, '0'))
    const edad = (AHORA - n.capa.fecha) * (0.5 + (1.5 * orden) / N)
    return { ...n.capa, veredicto: this.juicio(n.capa.veredicto, n.capa.id), id: n.baseArchivos + r, padre: n.capa.id, nombre: { es: nombre, en: nombre }, enDisco: bytes,
      logico: Math.max(0, bytes - 1900), recuperable: bytes, elementos: 1, fecha: Math.round(AHORA - edad), sinComprobar: false, hijos: 0, ignorada: this.callada(n.capa.id) || this.callados.has(n.baseArchivos + r) }
  }

  /** Posición por tamaño del archivo que ocupa el puesto `i` en otro orden. */
  private rango(n: Nodo, orden: Consulta['orden'], desc: boolean, i: number): number {
    const N = n.archivos
    const j = desc ? i : N - 1 - i
    if (orden === 'fecha') return (j * inverso(coprimo(N, 0.618), N)) % N
    if (orden === 'nombre') return ((N - 1 - j) * inverso(coprimo(N, 0.382), N)) % N
    return j
  }

  private puesto(n: Nodo, orden: Consulta['orden'], desc: boolean, r: number): number {
    const N = n.archivos
    let j = r
    if (orden === 'fecha') j = (r * coprimo(N, 0.618)) % N
    if (orden === 'nombre') j = N - 1 - ((r * coprimo(N, 0.382)) % N)
    return desc ? j : N - 1 - j
  }

  /** Se pidió no sugerir la capa o la que la contiene. */
  private callada(id: number): boolean {
    const padre = this.nodos.get(id)?.capa.padre
    return this.callados.has(id) || (padre != null && this.callada(padre))
  }

  protected rutaDe(id: number): string {
    const n = this.nodos.get(id)
    if (n) return n.ruta
    const d = this.duenoDe(id)
    return `${d.ruta}${this.gemelos.get(id)?.carpeta ?? ''}/${this.archivo(d, id - d.baseArchivos).nombre.es}`
  }

  /** Copia de la capa descontando lo que ya se retiró. */
  protected vigente(id: number): Capa {
    const n = this.nodos.get(id)
    if (!n) {
      const d = this.duenoDe(id)
      return this.archivo(d, id - d.baseArchivos)
    }
    const c = { ...n.capa, veredicto: this.juicio(n.capa.veredicto, id), ignorada: this.callada(id) }
    if (n.hijos.length) {
      const vivos = n.hijos.filter((h) => !this.retirado(h)).map((h) => this.vigente(h))
      const suma = (k: 'enDisco' | 'logico' | 'recuperable' | 'elementos') => vivos.reduce((t, h) => t + h[k], 0)
      Object.assign(c, { enDisco: suma('enDisco'), logico: suma('logico'), recuperable: suma('recuperable'), elementos: suma('elementos'), hijos: vivos.length })
    } else if (n.archivos) {
      for (const r of this.quitadosDe(n)) {
        const a = this.archivo(n, r)
        c.enDisco -= a.enDisco
        c.logico -= a.logico
        c.recuperable -= a.recuperable
        c.elementos--
        c.hijos--
      }
    }
    return c
  }

  private quitadosDe(n: Nodo): number[] {
    return [...this.retirados].filter((x) => x >= n.baseArchivos && x < n.baseArchivos + n.archivos).map((x) => x - n.baseArchivos)
  }

  ahora = () => AHORA + (this.percance === 'viejo' ? 5 * 3_600_000 : 0)

  async ubicaciones(): Promise<Ubicacion[]> {
    const { total, noAccesible } = this.def
    const usado = this.def.zonas.flatMap((z) => z.capas).reduce((t, c) => t + c.bytes, 0)
    const libre = Math.max(0, total - usado - noAccesible)
    return [
      { id: 1, tipo: 'personal', ruta: '/home/ana', total, libre },
      { id: 2, tipo: 'volumen', ruta: '/', total, libre },
      { id: 3, tipo: 'volumen', ruta: '/media/ana/Copias de seguridad', total: 4e12, libre: 0.21e12 },
    ]
  }

  /** Repite la forma de un análisis real: las capas aparecen según se leen. */
  async analizar(_: number, avisar: (p: Parcial) => void): Promise<Resumen> {
    this.pausada = this.detenida = false
    const todas = await this.zonas()
    const PASOS = 14
    let paso = 0
    const parcial = (estado: Parcial['estado']): Parcial => {
      const zonas = todas.map(({ zona, mayores }, i): ZonaVista => {
        const capas = mayores.slice(0, Math.max(0, Math.ceil((mayores.length * (paso - (i % 4))) / (PASOS - 4)))).map((c) => ({ ...c, veredicto: c.veredicto === 'listo' ? ('regenerable' as const) : c.veredicto }))
        const suma = (k: 'enDisco' | 'elementos') => capas.reduce((t, c) => t + c[k], 0)
        return { zona: { ...zona, enDisco: suma('enDisco'), elementos: suma('elementos'), hijos: capas.length }, mayores: capas }
      }).filter((z) => z.mayores.length)
      const suma = (k: 'enDisco' | 'elementos') => zonas.reduce((t, z) => t + z.zona[k], 0)
      return { estado, zonas, avance: { elementos: suma('elementos'), enDisco: suma('enDisco'), problemas: 0, zona: '/home/ana/.cache/tienda-2024/node_modules/.vite', milisegundos: paso * 240 } }
    }
    while (paso < PASOS && !this.detenida) {
      if (!this.pausada && !(this.quieta && paso === 8)) paso++
      avisar(parcial(this.pausada ? 'pausada' : 'analizando'))
      await new Promise((r) => setTimeout(r, 240))
    }
    const { avance } = parcial('comprobando')
    avisar({ estado: 'comprobando', avance, zonas: null })
    await new Promise((r) => setTimeout(r, 240))
    this.hayResultado = true
    const desconectado = this.percance === 'desconexion'
    this.aMedias = this.detenida || desconectado
    const problemas = this.detenida ? 0 : 12
    return { cancelado: this.aMedias, desconectado, problemas, sinPermiso: problemas && 9, ejemplos: problemas ? ['/var/lib/private', '/root', '/media/ana/USB/fotos'] : [], avance: { ...avance, problemas } }
  }

  async pausar(si: boolean): Promise<void> {
    this.pausada = si
  }

  async cancelar(): Promise<void> {
    this.detenida = true
  }

  async disco(): Promise<Disco | null> {
    if (!this.hayResultado) return null
    const usado = this.zonaIds.reduce((t, z) => t + this.nodos.get(z)!.hijos.reduce((u, h) => u + this.nodos.get(h)!.capa.enDisco, 0), 0)
    return { nombre: { es: 'Disco principal', en: 'Main disk' }, total: this.def.total, noAccesible: this.def.noAccesible,
      libre: Math.max(0, this.def.total - usado - this.def.noAccesible + this.borrado), analizado: AHORA }
  }

  async zonas(): Promise<ZonaVista[]> {
    const zonas = this.zonaIds.map((z) => this.vigente(z)).filter((z) => z.elementos > 0)
    return Promise.all(zonas.map(async (zona) => ({ zona, mayores: (await this.hijos(zona.id, { orden: 'enDisco', desc: true, desde: 0, cuantos: 90 })).capas })))
  }

  async hijos(id: number, q: Consulta): Promise<Pagina> {
    const n = this.nodos.get(id)
    if (n?.archivos) {
      if (q.veredicto && q.veredicto !== this.juicio(n.capa.veredicto, id)) return { total: 0, capas: [] }
      const huecos = this.quitadosDe(n).map((r) => this.puesto(n, q.orden, q.desc, r)).sort((a, b) => a - b)
      const total = n.archivos - huecos.length
      const capas: Capa[] = []
      for (let i = q.desde; i < Math.min(total, q.desde + q.cuantos); i++) {
        let p = i
        for (const h of huecos) if (h <= p) p++
        capas.push(this.archivo(n, this.rango(n, q.orden, q.desc, p)))
      }
      return { total, capas }
    }
    const ids = id === RAIZ ? this.zonaIds.flatMap((z) => this.nodos.get(z)!.hijos) : (n?.hijos ?? [])
    let capas = ids.filter((h) => !this.retirado(h)).map((h) => this.vigente(h)).filter((c) => c.elementos > 0)
    if (q.veredicto) capas = capas.filter((c) => c.veredicto === q.veredicto)
    const signo = q.desc ? -1 : 1
    capas.sort((a, b) => signo * (q.orden === 'nombre' ? a.nombre.es.localeCompare(b.nombre.es) : a[q.orden] - b[q.orden]) || a.id - b.id)
    return { total: capas.length, capas: capas.slice(q.desde, q.desde + q.cuantos) }
  }

  async ficha(id: number): Promise<Ficha> {
    const n = this.nodos.get(id)
    const d = n ?? this.duenoDe(id)
    const s = d.semilla!
    const f = FICHAS[s.clase]
    const ruta = this.rutaDe(id)
    return { ruta, queEs: f.que, propietario: f.de, siSeBorra: f.si, recuperar: f.rec, veredicto: this.juicio(s.veredicto, d.capa.id), fuente: null, herramienta: null, evidencias: evidencias(this.juicio(s.veredicto), !!s.dudosa), liberada: this.libre(d.capa.id) }
  }

  async liberar(id: number, cerrar: number[]): Promise<Liberacion> {
    await new Promise((r) => setTimeout(r, 120))
    if (this.vigente(id).veredicto === 'protegido') throw { motivo: 'protegido', detalle: null } satisfies Rechazo
    if (this.percance === 'abierto' && !cerrar.includes(4312)) return { liberada: false, abiertos: [{ id: 4312, nombre: 'Reproductor', cerrable: true }, { id: 77, nombre: 'Copias automáticas', cerrable: false }] }
    this.liberados.add(id)
    return { liberada: true, abiertos: [] }
  }

  async propuesta(): Promise<Capa[]> {
    return (await this.hijos(RAIZ, { orden: 'enDisco', desc: true, desde: 0, cuantos: 500, veredicto: 'listo' })).capas.filter((c) => !c.ignorada)
  }

  /** Solo lo borrado libera espacio: lo movido a la papelera sigue ocupando. */
  private get borrado(): number {
    return this.operaciones.reduce((t, o) => t + o.borrado, 0)
  }

  async registro(): Promise<EstadoRegistro> {
    if (this.percance === 'sin-registro') return { reconciliadas: [], danado: null, fallo: 'database disk image is malformed' }
    if (this.percance !== 'cierre') return { reconciliadas: [], danado: null, fallo: null }
    const plan = await this.planificar((await this.propuesta()).map((c) => c.id))
    const mitad = Math.ceil(plan.elementos.length / 2)
    const o = this.anotar(plan, 'papelera', plan.elementos.map((e, i) => (i < mitad ? this.hecho(e, 'papelera') : { ...this.elemento(e), estado: 'omitido', motivo: 'interrumpido' })))
    o.interrumpida = true
    return { reconciliadas: [o], danado: '/home/ana/.local/share/app.diskspace.desktop/historial.db', fallo: null }
  }

  async planificar(ids: number[]): Promise<Plan> {
    const capas = ids.flatMap((id) => {
      const hijos = this.nodos.get(id)?.hijos ?? []
      return hijos.length ? hijos.filter((h) => !this.retirado(h) && !this.callados.has(h)) : [id]
    }).map((id) => this.vigente(id))
    const RIESGO = { protegido: 0, 'en-uso': 1, 'decide-tu': 2, regenerable: 3, listo: 4 }
    capas.sort((a, b) => RIESGO[a.veredicto] - RIESGO[b.veredicto] || b.enDisco - a.enDisco)
    const id = this.planes.size + 1
    const elementos = await Promise.all(capas.map(async (c, i): Promise<ElementoPlan> => {
      const f = await this.ficha(c.id)
      const e = id * 10_000 + i
      this.capaDe.set(e, c.id)
      return { id: e, nombre: c.nombre, ruta: f.ruta, categoria: c.categoria, veredicto: c.veredicto, enDisco: c.enDisco, recuperable: c.recuperable, recuperableEsMaximo: c.recuperableEsMaximo,
        archivos: c.elementos, nube: false, siSeBorra: f.siSeBorra, recuperar: f.recuperar, herramienta: null, evidencias: f.evidencias, motivo: null, detalle: null }
    }))
    const pon = (i: number, cambios: Partial<ElementoPlan>) => elementos[i] && Object.assign(elementos[i], cambios)
    if (this.percance === 'pegas') {
      pon(0, { nube: true })
      pon(elementos.length - 1, { motivo: 'herramienta', herramienta: 'brew cleanup' })
      pon(elementos.length - 2, { motivo: 'en-uso', detalle: 'node (4312)' })
      pon(elementos.length - 3, { motivo: 'sin-papelera' })
      pon(elementos.length - 4, { motivo: 'protegido', detalle: '/home/ana/.cache/tienda-2024/.ssh' })
    }
    if (this.percance === 'no-cabe') elementos.filter((e) => e.veredicto === 'decide-tu').forEach((e) => Object.assign(e, { motivo: 'sin-papelera' }))
    elementos.sort((a, b) => Number(!!a.motivo) - Number(!!b.motivo))
    const plan = { id, creado: AHORA, elementos, instantaneas: this.percance === 'pegas' }
    this.planes.set(id, plan)
    return plan
  }

  private elemento(e: ElementoPlan): ElementoHistorial {
    return { id: e.id, nombre: e.nombre, ruta: e.ruta, categoria: e.categoria, veredicto: e.veredicto, evidencias: e.evidencias, enDisco: e.enDisco, recuperable: e.recuperable, archivos: e.archivos, estado: 'pendiente', motivo: null, detalle: null, restaurable: false }
  }

  private hecho(e: ElementoPlan, modo: ModoLimpieza): ElementoHistorial {
    this.retirados.add(this.capaDe.get(e.id)!)
    return { ...this.elemento(e), estado: modo === 'papelera' ? 'en-papelera' : 'borrado', restaurable: modo === 'papelera' }
  }

  private anotar(plan: Plan, modo: ModoLimpieza, elementos: ElementoHistorial[]): Operacion {
    const o: Operacion = { id: plan.id, fecha: AHORA, modo, cancelada: false, interrumpida: false, enPapelera: 0, borrado: 0, medido: null, elementos }
    this.operaciones.unshift(o)
    return this.sumar(o)
  }

  private sumar(o: Operacion): Operacion {
    const suma = (x: ElementoHistorial['estado']) => o.elementos.reduce((t, e) => t + (e.estado === x ? e.recuperable : 0), 0)
    Object.assign(o, { enPapelera: suma('en-papelera'), borrado: suma('borrado') })
    if (o.borrado) o.medido = o.borrado
    return o
  }

  /** Recorre elementos con el ritmo de una operación real. `false` si se detuvo. */
  private async recorrer<T extends { nombre: Capa['nombre'] }>(v: T[], avisar: (a: AvanceOperacion) => void, f: (e: T, i: number) => void, frenar = false): Promise<boolean> {
    this.parada = false
    for (const [i, e] of v.entries()) {
      avisar({ hechos: i, total: v.length, nombre: e.nombre })
      while (frenar && i === Math.floor(v.length / 3) && !this.parada) await new Promise((r) => setTimeout(r, 50))
      await new Promise((r) => setTimeout(r, Math.min(40, 700 / v.length)))
      if (this.parada) return false
      f(e, i)
    }
    return true
  }

  async ejecutar(id: number, modo: ModoLimpieza, elegidos: number[], personales: boolean, avisar: (a: AvanceOperacion) => void): Promise<Operacion> {
    const plan = this.planes.get(id)!
    if (this.percance === 'lleno') throw { motivo: 'disco-lleno', detalle: 'No space left on device (os error 28)' } satisfies Rechazo
    const lista = plan.elementos.filter((e) => elegidos.includes(e.id))
    const hechos: ElementoHistorial[] = lista.map((e) => this.elemento(e))
    const no = (i: number, motivo: MotivoLimpieza, detalle: string | null = null) => (hechos[i] = { ...hechos[i]!, estado: 'omitido', motivo, detalle })
    const entera = await this.recorrer(lista, avisar, (e, i) => {
      if (modo === 'definitivo' && !personales && lista.length > 1 && e.veredicto === 'decide-tu') no(i, 'personal-en-grupo')
      else if (this.percance === 'parcial' && i === 1) no(i, 'cambiado')
      else if (this.percance === 'parcial' && i === 2) no(i, 'en-uso', 'node (4312)')
      else hechos[i] = this.hecho(e, modo)
    }, this.percance === 'lenta')
    hechos.forEach((e, i) => e.estado === 'pendiente' && no(i, 'cancelado'))
    const o = this.anotar(plan, modo, hechos)
    o.cancelada = !entera
    return o
  }

  async detener(): Promise<void> {
    this.parada = true
  }

  private async cambiar(ids: number[], avisar: (a: AvanceOperacion) => void, f: (e: ElementoHistorial, i: number) => void): Promise<Operacion[]> {
    const ops = this.operaciones.filter((o) => o.elementos.some((e) => ids.includes(e.id)))
    await this.recorrer(ops.flatMap((o) => o.elementos).filter((e) => ids.includes(e.id)), avisar, f)
    return structuredClone(ops.map((o) => this.sumar(o)))
  }

  restaurar(ids: number[], otroNombre: boolean, avisar: (a: AvanceOperacion) => void): Promise<Operacion[]> {
    return this.cambiar(ids, avisar, (e, i) => {
      if (this.percance === 'ocupado' && i === 0 && !otroNombre) {
        e.motivo = 'destino-ocupado'
        return
      }
      this.retirados.delete(this.capaDe.get(e.id)!)
      Object.assign(e, { estado: 'restaurado', restaurable: false, motivo: null, detalle: otroNombre ? `${e.ruta} (2)` : null })
    })
  }

  vaciar(ids: number[], avisar: (a: AvanceOperacion) => void): Promise<Operacion[]> {
    return this.cambiar(ids, avisar, (e) => Object.assign(e, { estado: 'borrado', restaurable: false }))
  }

  async historial(): Promise<Operacion[]> {
    return structuredClone(this.operaciones)
  }

  async exportar(csv: boolean): Promise<string> {
    return `/home/ana/Descargas/diskspace-historial-2026-12-20.${csv ? 'csv' : 'json'}`
  }
}

function evidencias(v: Veredicto, dudosa: boolean): Evidencia[] {
  if (v === 'protegido') return [{ tipo: 'proteccion', estado: 'en-contra', detalle: null }]
  const lista: Omit<Evidencia, 'detalle'>[] = [
    { tipo: 'proteccion', estado: 'a-favor' },
    { tipo: 'abierto', estado: 'a-favor' },
    { tipo: 'referencia', estado: v === 'en-uso' ? 'en-contra' : dudosa ? 'no-comprobable' : 'a-favor' },
  ]
  if (v === 'decide-tu') lista.push({ tipo: 'copia-unica', estado: 'en-contra' })
  if (v === 'listo' || v === 'regenerable') lista.push({ tipo: 'regenerable', estado: 'a-favor' })
  const donde = '~/.local/share/applications/ejemplo.desktop'
  return lista.map((e) => ({ ...e, detalle: v === 'en-uso' && e.tipo === 'referencia' ? { es: `Lo menciona ${donde}.`, en: `Mentioned by ${donde}.` } : null }))
}
