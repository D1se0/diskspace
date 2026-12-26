import type { AvanceOperacion } from './contrato/AvanceOperacion'
import type { Capa } from './contrato/Capa'
import type { Disco } from './contrato/Disco'
import type { AvanceCopias } from './contrato/AvanceCopias'
import type { Copias } from './contrato/Copias'
import type { Avance } from './contrato/Avance'
import type { ElementoPlan } from './contrato/ElementoPlan'
import type { EstadoRegistro } from './contrato/EstadoRegistro'
import type { EstadoSesion } from './contrato/EstadoSesion'
import type { ModoLimpieza } from './contrato/ModoLimpieza'
import type { Operacion } from './contrato/Operacion'
import type { Parcial } from './contrato/Parcial'
import type { Plan } from './contrato/Plan'
import type { Rechazo } from './contrato/Rechazo'
import type { Programa } from './contrato/Programa'
import type { Resumen } from './contrato/Resumen'
import type { Ubicacion } from './contrato/Ubicacion'
import type { Veredicto } from './contrato/Veredicto'
import type { ZonaVista as ZonaLeida } from './contrato/ZonaVista'
import { isTauri } from '@tauri-apps/api/core'
import { NOMBRES_CONJUNTO, type NombreConjunto } from './datos/conjuntos'
import { Actualizacion } from './actualizacion.svelte'
import type { FuenteDatos } from './datos/fuente'
import { FuenteRust } from './datos/rust'
import { PERCANCES, type Percance } from './datos/simulador'
import { Simulador } from './datos/simulador-producto'
import { mostrable } from './formato'
import { DICCIONARIOS, type Idioma } from './i18n'
import type { Contenido, Paso } from './mapa/geometria'
import { apariencia } from './ui/apariencia.svelte'

export type Tema = 'auto' | 'claro' | 'oscuro'
export type Vista = 'mapa' | 'lista'
/** Las secciones de la app, en el orden en que se ofrecen. */
export const SECCIONES = ['disco', 'objetivo', 'buscar', 'copias', 'proyectos', 'crecido', 'historial', 'ignorados', 'informe'] as const
export type Seccion = (typeof SECCIONES)[number]
export interface PasoVisto extends Paso { capa: Capa; contenido: Contenido }
export interface ZonaVista { zona: Capa; contenido: Contenido }

/** Lo que se está haciendo con archivos ahora mismo. */
export interface Trabajo { accion: ModoLimpieza | 'restaurar' | 'vaciar'; avance: AvanceOperacion | null; deteniendo: boolean }
/** Lo que pasó de verdad con la última acción. */
export interface Desenlace { accion: Trabajo['accion']; operaciones: Operacion[]; ids: Set<number> }

const MAYORES = 90
const VEREDICTOS: Veredicto[] = ['listo', 'regenerable', 'decide-tu', 'en-uso', 'protegido']
export { VEREDICTOS }

export const seleccionable = (c: Capa) => c.veredicto !== 'en-uso' && c.veredicto !== 'protegido' && c.enDisco > 0

/** Tauri entrega el fallo del núcleo tal cual; cualquier otra cosa es un error nuestro. */
export const rechazoDe = (e: unknown): Rechazo => (typeof e === 'object' && e !== null && 'motivo' in e ? (e as Rechazo) : { motivo: 'otro', detalle: String(e) })

function guardado<T extends string>(clave: string, validos: readonly T[], omision: T): T {
  const v = localStorage.getItem(clave) as T | null
  return v && validos.includes(v) ? v : omision
}

const contenidoDe = ({ zona, mayores }: ZonaLeida): Contenido => ({ bytes: zona.enDisco, elementos: zona.elementos, hijos: zona.hijos, mayores })

/** Tamaños de texto, en tanto por ciento. */
export const TAMANOS = [100, 125, 150, 200] as const

class Estado {
  fuente: FuenteDatos
  actualizacion: Actualizacion
  fase = $state<EstadoSesion>('vacia')
  ubicaciones = $state.raw<Ubicacion[]>([])
  ubicacion = $state.raw<Ubicacion | null>(null)
  avance = $state.raw<Avance | null>(null)
  resumen = $state.raw<Resumen | null>(null)
  /** Detalle técnico del último fallo. */
  fallo = $state<string | null>(null)
  /** Una orden de pausa o de parada va de camino. */
  parando = $state(false)
  leyendo = $derived(this.fase === 'analizando' || this.fase === 'pausada' || this.fase === 'comprobando')
  disco = $state.raw<Disco | null>(null)
  zonas = $state.raw<ZonaVista[]>([])
  camino = $state.raw<PasoVisto[]>([])
  seleccion = $state.raw<Map<number, Capa>>(new Map())
  porVeredicto = $state.raw<Record<Veredicto, number>>({ listo: 0, regenerable: 0, 'decide-tu': 0, 'en-uso': 0, protegido: 0 })
  propuesta = $state.raw<Capa[]>([])
  fichaDe = $state.raw<Capa | null>(null)
  bandejaAbierta = $state(true)
  /** La persona ha leído los riesgos de borrar lo suyo para siempre. Vale solo para el plan abierto. */
  desbloqueado = $state(false)
  filtro = $state<Veredicto | null>(null)
  vista = $state<Vista>(guardado('vista', ['mapa', 'lista'], 'mapa'))
  tema = $state<Tema>(guardado('tema', ['auto', 'claro', 'oscuro'], 'auto'))
  idioma = $state<Idioma>(guardado('idioma', ['es', 'en', 'pseudo'], navigator.language.startsWith('es') ? 'es' : 'en'))
  texto = $state(Number(guardado('texto', ['100', '125', '150', '200'], '100')))
  leyenda = $state(localStorage.getItem('leyenda-vista') !== '1')
  /** Lo que ocupa la ventana cuando hay resultado: una sección o la revisión de un plan. */
  pantalla = $state<Seccion | 'revision'>('disco')
  /** Desde dónde se abrió la revisión. */
  private origen: Seccion = 'disco'
  /** Lo escrito en cada sección se conserva al cambiar de una a otra. */
  busqueda = $state('')
  gigas = $state(20)
  copias = $state.raw<Copias | null>(null)
  /** Hay una búsqueda de duplicados en marcha. */
  comparando = $state(false)
  avanceCopias = $state.raw<AvanceCopias | null>(null)
  /** Copias que la persona quiere retirar. */
  marcadas = $state.raw<Set<number>>(new Set())
  /** Para saber si el resultado se ha quedado viejo. */
  reloj = $state(0)
  viejoVisto = $state(false)
  /** Capas que contienen a las que se han visto fuera del mapa. */
  private linajes = new Map<number, number[]>()
  plan = $state.raw<Plan | null>(null)
  /** Elementos del plan que la persona ha quitado. */
  descartados = $state.raw<Set<number>>(new Set())
  preparando = $state(false)
  trabajo = $state.raw<Trabajo | null>(null)
  desenlace = $state.raw<Desenlace | null>(null)
  /** Una petición que no se pudo atender. */
  rechazo = $state.raw<Rechazo | null>(null)
  registro = $state.raw<EstadoRegistro | null>(null)
  historial = $state.raw<Operacion[] | null>(null)
  aviso = $state('')
  ocupada = $state(false)
  /** Cambia cuando los datos cambian: indica a la lista que recargue. */
  version = $state(0)
  /** Distingue un asentamiento de una simple navegación. */
  asentar = false
  /** Las capas están cayendo: la escala y la bandeja no cambian hasta que acaben. */
  asentando = $state(false)
  private turno = 0
  /** Pieza que debe recuperar el foco al volver de nivel. */
  regreso: string | null = null
  t = $derived(DICCIONARIOS[this.idioma])

  ampliar(tanto: number): void {
    this.texto = tanto
    localStorage.setItem('texto', String(tanto))
    void this.fuente.ampliar?.(tanto / 100).then(() => apariencia.ampliar(tanto / 100))
  }

  constructor() {
    const q = new URLSearchParams(location.search)
    const pedido = q.get('datos') as NombreConjunto | null
    this.fuente = isTauri() ? new FuenteRust() : new Simulador(pedido && NOMBRES_CONJUNTO.includes(pedido) ? pedido : 'normal', q.has('escena'), q.get('escena') === 'quieta', PERCANCES.find((p): p is Percance => p === q.get('percance')) ?? null)
    this.actualizacion = new Actualizacion(this.fuente)
    this.reloj = this.fuente.ahora()
    setInterval(() => (this.reloj = this.fuente.ahora()), 60_000)
  }

  private async contenido(c: Capa, desde = 0): Promise<Contenido> {
    const p = await this.fuente.hijos(c.id, { orden: 'enDisco', desc: true, desde, cuantos: MAYORES })
    if (!desde) return { bytes: c.enDisco, elementos: c.elementos, hijos: p.total, mayores: p.capas }
    let [bytes, elementos] = [c.enDisco, c.elementos]
    for (let i = 0; i < desde; i += 500) {
      const previos = await this.fuente.hijos(c.id, { orden: 'enDisco', desc: true, desde: i, cuantos: Math.min(500, desde - i) })
      for (const h of previos.capas) {
        bytes -= h.enDisco
        elementos -= h.elementos
      }
    }
    return { bytes: Math.max(0, bytes), elementos, hijos: p.total - desde, mayores: p.capas }
  }

  /** Al abrir la app: el último resultado o la elección de ubicación. */
  async iniciar(): Promise<void> {
    void this.actualizacion.iniciar()
    this.ubicaciones = await this.fuente.ubicaciones()
    // Antes que el disco: puede haber algo a medias que contar.
    this.registro = await this.fuente.registro()
    if (await this.fuente.disco()) await this.cargar()
  }

  /** Cuando pasa una hora, el disco ya puede ser otro. */
  get viejo(): boolean {
    return !!this.disco && !this.viejoVisto && this.reloj - this.disco.analizado > 3_600_000
  }

  /** Repite el análisis de la misma ubicación, o deja elegirla si no se sabe cuál era. */
  async repetir(): Promise<void> {
    if (this.ubicacion) await this.analizar(this.ubicacion)
    else await this.elegir()
  }

  async ir(a: Seccion): Promise<void> {
    if (this.ocupada || this.leyendo || this.asentando) return
    this.rechazo = null
    this.fichaDe = null
    if (a === 'historial') return this.verHistorial()
    this.pantalla = a
  }

  /** Vuelve a la elección sin perder el resultado que haya. */
  async elegir(): Promise<void> {
    this.ubicaciones = await this.fuente.ubicaciones()
    this.fase = 'vacia'
    this.pantalla = 'disco'
    this.fichaDe = null
  }

  async analizar(u: Ubicacion): Promise<void> {
    if (this.leyendo || this.ocupada) return
    if (this.comparando) await this.detenerCopias()
    this.linajes.clear()
    Object.assign(this, { pantalla: 'disco', copias: null, marcadas: new Set(), viejoVisto: false, plan: null, desenlace: null, rechazo: null, fase: 'analizando', ubicacion: u, fallo: null, resumen: null, avance: null, fichaDe: null, filtro: null, disco: null, zonas: [], camino: [], seleccion: new Map(), parando: false })
    try {
      this.resumen = await this.fuente.analizar(u.id, (p) => this.recibir(p))
      this.zonas = []
      await this.cargar()
      this.aviso = this.t.lectura.lista
    } catch (e) {
      // El resultado anterior sigue disponible desde la elección de ubicación.
      if (await this.fuente.disco()) await this.cargar()
      await this.elegir()
      this.fallo = String(e)
    }
  }

  private recibir(p: Parcial): void {
    // Un aviso rezagado no debe reabrir un análisis terminado.
    if (!this.leyendo) return
    if (p.estado !== this.fase) this.parando = false
    this.fase = p.estado
    this.avance = p.avance
    if (!p.zonas) return
    // Mientras se lee, los identificadores cambian: cada capa se sigue por su nombre.
    const vistos = new Map<string, number>()
    const propio = (c: Capa): number => {
      let n = 0
      for (const x of `${c.zona}/${c.categoria}/${c.nombre.es.replace(/[\d.]+/g, '')}`) n = (n * 31 + x.codePointAt(0)!) % 1e12
      const k = String(n)
      const veces = vistos.get(k) ?? 0
      vistos.set(k, veces + 1)
      return -(n * 100 + Math.min(99, veces) + 1)
    }
    const orden = this.zonas.map((z) => z.zona.zona)
    const lugar = (z: ZonaVista) => (orden.includes(z.zona.zona) ? orden.indexOf(z.zona.zona) : 99)
    this.zonas = p.zonas
      .filter((z) => z.zona.elementos > 0)
      .map((z): ZonaVista => {
        const zona = { ...z.zona, id: propio(z.zona) }
        return { zona, contenido: { ...contenidoDe(z), mayores: z.mayores.map((c) => ({ ...c, id: propio(c), padre: zona.id, hijos: 0 })) } }
      })
      .sort((a, b) => lugar(a) - lugar(b) || b.zona.enDisco - a.zona.enDisco)
  }

  async pausar(si: boolean): Promise<void> {
    this.parando = true
    await this.fuente.pausar(si)
  }

  async detener(): Promise<void> {
    this.parando = true
    await this.fuente.cancelar()
  }

  get ahora(): number {
    return this.disco?.analizado ?? this.fuente.ahora()
  }

  async cargar(): Promise<void> {
    const [disco, zonas, propuesta] = await Promise.all([this.fuente.disco(), this.fuente.zonas(), this.fuente.propuesta()])
    const vistas = zonas.map((z): ZonaVista => ({ zona: z.zona, contenido: contenidoDe(z) }))
    // El testigo más alto va junto a la regla: así las fechas se leen mejor.
    if (!this.zonas.length) vistas.sort((a, b) => b.zona.enDisco - a.zona.enDisco)
    else {
      const antes = this.zonas.map((z) => z.zona.id)
      const lugar = (z: ZonaVista) => (antes.includes(z.zona.id) ? antes.indexOf(z.zona.id) : 99)
      vistas.sort((a, b) => lugar(a) - lugar(b))
    }
    const suma = { listo: 0, regenerable: 0, 'decide-tu': 0, 'en-uso': 0, protegido: 0 }
    const todas = await this.fuente.hijos(0, { orden: 'enDisco', desc: true, desde: 0, cuantos: 10_000 })
    for (const c of todas.capas) suma[c.veredicto] += c.enDisco
    this.disco = disco
    this.propuesta = propuesta
    this.porVeredicto = suma
    this.zonas = vistas
    this.fase = 'lista'
    this.reloj = this.fuente.ahora()
    this.version++
    if (this.copias) await this.releerCopias()
  }

  async abrir(capa: Capa, desde = 0, nivel = this.camino.length): Promise<void> {
    if (!capa.hijos) return
    const contenido = await this.contenido(capa, desde)
    this.camino = [...this.camino.slice(0, nivel), { id: capa.id, desde, capa, contenido }]
    this.fichaDe = null
  }

  volverA(nivel: number): void {
    const p = this.camino[nivel]
    if (p) this.regreso = `${nivel ? `f${nivel - 1}:` : 'n'}${p.desde ? `s${p.id}-${p.desde}` : `c${p.id}`}`
    this.camino = this.camino.slice(0, nivel)
    this.fichaDe = null
  }

  /** Abre en el disco una capa vista en otra sección. */
  async abrirDesde(c: Capa): Promise<void> {
    if (this.ocupada) return
    if (this.pantalla !== 'disco') {
      this.pantalla = 'disco'
      await this.abrir(c, 0, 0)
    } else await this.abrir(c, 0, this.camino.findIndex((p) => p.id === c.padre) + 1)
  }

  /** Recuerda dónde está una capa que no se ha encontrado bajando por el mapa. */
  situar(c: Capa, linaje: number[]): void {
    this.linajes.set(c.id, linaje)
  }

  /** La capa o una que la contiene está en la bandeja. */
  enBandeja(c: Capa): number | null {
    if (this.seleccion.has(c.id)) return c.id
    if (c.padre !== null && this.seleccion.has(c.padre)) return c.padre
    const encima = this.linajes.get(c.id)?.find((x) => this.seleccion.has(x))
    if (encima !== undefined) return encima
    // Cualquiera de los niveles abiertos por encima, no solo el inmediato.
    const nivel = this.camino.findIndex((p) => p.id === c.padre)
    for (const p of this.camino.slice(0, nivel + 1)) {
      if (this.seleccion.has(p.id)) return p.id
      if (p.capa.padre !== null && this.seleccion.has(p.capa.padre)) return p.capa.padre
    }
    return null
  }

  alternar(c: Capa): void {
    if (this.ocupada || this.asentando || this.leyendo) return
    const s = new Map(this.seleccion)
    const dentro = this.enBandeja(c)
    if (dentro !== null) s.delete(dentro)
    else {
      if (!seleccionable(c)) {
        this.aviso = c.veredicto === 'en-uso' ? this.t.bloqueado['en-uso'] : this.t.bloqueado.protegido
        return
      }
      // Una capa ya incluye a sus descendientes: no se cuentan dos veces.
      const descendientes = this.camino.findIndex((p) => p.id === c.id)
      for (const [id, x] of s) if (x.padre === c.id || this.linajes.get(id)?.includes(c.id) || (descendientes >= 0 && this.camino.slice(descendientes).some((p) => p.id === x.padre))) s.delete(id)
      s.set(c.id, c)
      if (s.size === 1) this.bandejaAbierta = true
    }
    this.seleccion = s
    this.desenlace = null
    this.aviso = this.t.enBandejaAhora(dentro === null, mostrable(this.nombre(c.nombre)), s.size)
  }

  async revisarPropuesta(): Promise<void> {
    if (this.ocupada || this.asentando) return
    const s = new Map(this.seleccion)
    for (const c of this.propuesta) {
      for (const [id, x] of s) if (x.padre === c.id) s.delete(id)
      s.set(c.id, c)
    }
    this.seleccion = s
    this.bandejaAbierta = true
    this.fichaDe = null
    this.desenlace = null
    await this.revisar()
  }

  /** Sin registro no se retira nada: no se podría deshacer. */
  get puedeRetirar(): boolean {
    return !!this.registro && !this.registro.fallo
  }

  /** Prepara el plan con lo que hay en la bandeja y lo enseña. */
  async revisar(): Promise<void> {
    if (this.seleccion.size) await this.preparar(() => this.fuente.planificar([...this.seleccion.keys()]))
  }

  /** Pide un plan y lo enseña. No cambia nada. */
  async preparar(f: () => Promise<Plan>): Promise<void> {
    if (!this.puedeRetirar || this.ocupada || this.asentando) return
    this.ocupada = this.preparando = true
    this.rechazo = null
    try {
      this.plan = await f()
      this.descartados = new Set()
      this.desbloqueado = false
      if (this.pantalla !== 'revision') this.origen = this.pantalla
      this.pantalla = 'revision'
    } catch (e) {
      this.rechazo = rechazoDe(e)
    } finally {
      this.ocupada = this.preparando = false
    }
  }

  /** Lo que se haría: a la papelera va lo que tiene motivo nulo. */
  elegidos(modo: ModoLimpieza): ElementoPlan[] {
    const v = (this.plan?.elementos ?? []).filter((e) => !this.descartados.has(e.id) && (!e.motivo || (modo === 'definitivo' && e.motivo === 'sin-papelera')))
    // Lo de la persona no se borra para siempre hasta que lo desbloquea.
    return modo === 'definitivo' && !this.desbloqueado ? v.filter((e) => e.veredicto !== 'decide-tu') : v
  }

  descartar(id: number, si: boolean): void {
    if (this.ocupada) return
    // Si cambia la lista, hay que volver a mirarla.
    this.desbloqueado = false
    const s = new Set(this.descartados)
    if (si) s.add(id)
    else s.delete(id)
    this.descartados = s
  }

  cerrarPantalla(): void {
    if (this.ocupada) return
    this.pantalla = this.pantalla === 'revision' ? this.origen : 'disco'
    this.plan = null
    this.rechazo = null
    this.fichaDe = null
  }

  async buscarCopias(minimo: number): Promise<void> {
    if (this.comparando || this.ocupada) return
    Object.assign(this, { comparando: true, avanceCopias: null, copias: null, marcadas: new Set(), rechazo: null })
    try {
      this.copias = await this.fuente.buscarCopias(minimo, (a) => (this.avanceCopias = a))
    } catch (e) {
      this.rechazo = rechazoDe(e)
    } finally {
      this.comparando = false
    }
  }

  async detenerCopias(): Promise<void> {
    await this.fuente.cancelarCopias()
  }

  private async releerCopias(): Promise<void> {
    this.copias = await this.fuente.copias()
    const hay = new Set(this.copias?.grupos.flatMap((g) => g.copias.map((c) => c.capa.id)))
    this.marcadas = new Set([...this.marcadas].filter((id) => hay.has(id)))
  }

  /** Quita el bloqueo de una capa. Devuelve los programas que aún la tienen abierta. */
  async liberar(c: Capa, cerrar: number[]): Promise<Programa[] | null> {
    if (this.ocupada) return null
    this.rechazo = null
    try {
      const r = await this.fuente.liberar(c.id, cerrar)
      if (r.abiertos.length) return r.abiertos
      await this.cargar()
      if (this.fichaDe?.id === c.id) {
        // Un grupo desaparece al cambiar de veredicto: sus partes se unen a otro.
        const sigue = await this.fuente.ficha(c.id)
        this.fichaDe = sigue ? { ...c, veredicto: sigue.veredicto } : null
        if (!sigue && this.camino.some((p) => p.id === c.id)) this.camino = []
      }
      if (r.liberada) this.aviso = this.t.desbloqueo.quitado(mostrable(this.nombre(c.nombre)))
    } catch (e) {
      this.rechazo = rechazoDe(e)
    }
    return null
  }

  async ignorar(c: Capa): Promise<void> {
    if (this.ocupada) return
    this.rechazo = null
    try {
      await this.fuente.ignorar(c.id)
      if (this.fichaDe?.id === c.id) this.fichaDe = { ...c, ignorada: true }
      this.aviso = this.t.yaIgnorada(mostrable(this.nombre(c.nombre)))
      await this.cargar()
    } catch (e) {
      this.rechazo = rechazoDe(e)
    }
  }

  async noIgnorar(id: number): Promise<void> {
    this.rechazo = null
    try {
      await this.fuente.noIgnorar(id)
      await this.cargar()
    } catch (e) {
      this.rechazo = rechazoDe(e)
    }
  }

  /** Devuelve por qué no se pudo, o nada si se pidió bien. */
  async abrirUbicacion(c: Capa): Promise<Rechazo | null> {
    try {
      await this.fuente.abrirUbicacion(c.id)
      this.aviso = this.t.abierta
      return null
    } catch (e) {
      return rechazoDe(e)
    }
  }

  private avanzar = (avance: AvanceOperacion): void => {
    if (this.trabajo) this.trabajo = { ...this.trabajo, avance }
  }

  /** Hace algo con archivos y cuenta lo que pasó. `false` si no se pudo ni empezar. */
  private async obrar(accion: Trabajo['accion'], ids: number[], f: () => Promise<Operacion[]>): Promise<boolean> {
    if (this.ocupada || !ids.length) return false
    this.ocupada = true
    this.rechazo = null
    // Dos veces el mismo texto no se anuncian: el lector necesita que cambie.
    this.aviso = ''
    this.trabajo = { accion, avance: null, deteniendo: false }
    try {
      this.desenlace = { accion, operaciones: await f(), ids: new Set(ids) }
      return true
    } catch (e) {
      this.rechazo = rechazoDe(e)
      return false
    } finally {
      this.trabajo = null
      this.ocupada = false
    }
  }

  async confirmar(modo: ModoLimpieza): Promise<void> {
    const plan = this.plan
    if (!plan || this.asentando) return
    const ids = this.elegidos(modo).map((e) => e.id)
    const personales = modo === 'definitivo' && this.desbloqueado
    if (!(await this.obrar(modo, ids, async () => [await this.fuente.ejecutar(plan.id, modo, ids, personales, this.avanzar)]))) return
    this.plan = null
    this.pantalla = 'disco'
    // Desde un nivel interior primero se vuelve a la superficie; ahí se ve bajar el testigo.
    this.camino = []
    this.fichaDe = null
    this.asentando = true
    this.asentar = true
    await this.cargar()
    // La bandeja espera a que las capas se asienten; deshacer lo interrumpe.
    const turno = ++this.turno
    if (!matchMedia('(prefers-reduced-motion: reduce)').matches) await new Promise((r) => setTimeout(r, 960))
    if (turno === this.turno) this.recoger()
  }

  private recoger(): void {
    this.turno++
    this.asentando = false
    this.seleccion = new Map()
  }

  async detenerTrabajo(): Promise<void> {
    if (!this.trabajo) return
    this.trabajo = { ...this.trabajo, deteniendo: true }
    await this.fuente.detener()
  }

  async restaurar(ids: number[], otroNombre = false): Promise<void> {
    if (await this.obrar('restaurar', ids, () => this.fuente.restaurar(ids, otroNombre, this.avanzar))) await this.despues()
  }

  async vaciar(ids: number[]): Promise<void> {
    if (await this.obrar('vaciar', ids, () => this.fuente.vaciar(ids, this.avanzar))) await this.despues()
  }

  private async despues(): Promise<void> {
    this.recoger()
    const d = this.desenlace!
    const tratados = d.operaciones.flatMap((o) => o.elementos).filter((e) => d.ids.has(e.id))
    if (d.accion === 'restaurar' && tratados.every((e) => e.estado === 'restaurado')) {
      this.aviso = this.t.limpieza.deshecho
      this.desenlace = null
    }
    if (this.pantalla === 'historial') this.historial = await this.fuente.historial()
    if (this.fase !== 'lista') return
    this.asentar = true
    this.camino = []
    this.fichaDe = null
    await this.cargar()
  }

  async verHistorial(): Promise<void> {
    if (this.ocupada || this.leyendo) return
    this.rechazo = null
    this.desenlace = null
    this.pantalla = 'historial'
    try {
      this.historial = await this.fuente.historial()
    } catch (e) {
      this.historial = []
      this.rechazo = rechazoDe(e)
    }
  }

  get bytesBandeja(): number {
    let n = 0
    for (const c of this.seleccion.values()) n += c.recuperable
    return n
  }

  nombre(c: { es: string; en: string }): string {
    return this.idioma === 'en' ? c.en : c.es
  }
}

export const app = new Estado()
