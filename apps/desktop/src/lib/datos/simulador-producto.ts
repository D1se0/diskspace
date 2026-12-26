import type { AvanceDescarga } from '../contrato/AvanceDescarga'
import type { AvanceCopias } from '../contrato/AvanceCopias'
import type { Busqueda } from '../contrato/Busqueda'
import type { Cambio } from '../contrato/Cambio'
import type { Capa } from '../contrato/Capa'
import type { Comparacion } from '../contrato/Comparacion'
import type { Copias } from '../contrato/Copias'
import type { Coste } from '../contrato/Coste'
import type { Elegido } from '../contrato/Elegido'
import type { EstadoGit } from '../contrato/EstadoGit'
import type { FalloActualizacion } from '../contrato/FalloActualizacion'
import type { FormatoInforme } from '../contrato/FormatoInforme'
import type { Foto } from '../contrato/Foto'
import type { GrupoCopias } from '../contrato/GrupoCopias'
import type { Hallazgo } from '../contrato/Hallazgo'
import type { Ignorado } from '../contrato/Ignorado'
import type { Novedad } from '../contrato/Novedad'
import type { Plan } from '../contrato/Plan'
import type { Proyecto } from '../contrato/Proyecto'
import type { Rechazo } from '../contrato/Rechazo'
import type { Resultados } from '../contrato/Resultados'
import type { Reunion } from '../contrato/Reunion'
import type { Textos } from '../contrato/Textos'
import type { Version } from '../contrato/Version'
import { CLAVES, plegar, trozos, type Clave } from '../filtros'
import type { FuenteDatos } from './fuente'
import { AHORA, SimuladorDisco, type Nodo } from './simulador'
import { FICHAS, type Clase } from './textos-ficha'

const DIA = 86_400_000
const COSTES: Partial<Record<Clase, Coste>> = { dependencias: 'descarga', compilacion: 'trabajo', cacheTrabajo: 'trabajo', modelos: 'mucho', contenedores: 'mucho', juego: 'mucho', emuladores: 'mucho' }
const PORQUE: Record<Coste, Textos> = {
  nada: { es: 'No he encontrado nada que lo necesite y no tendrás que hacer nada después.', en: 'I found nothing that needs it, and you will not have to do anything afterwards.' },
  descarga: { es: 'Hace falta para llegar a la cantidad. Se vuelve a descargar cuando lo necesites.', en: 'Needed to reach the amount. It downloads again when you need it.' },
  trabajo: { es: 'Hace falta para llegar a la cantidad. Se vuelve a generar, con tiempo de procesador.', en: 'Needed to reach the amount. It is built again, using processor time.' },
  mucho: { es: 'Es de lo último que elijo: recuperarlo lleva descargas grandes o preparación.', en: 'One of my last choices: getting it back takes large downloads or some setup.' },
}
const GRADOS: Coste[] = ['nada', 'descarga', 'trabajo', 'mucho']
/** Archivos por carpeta en los que se busca: el ejemplo tiene un millón y no los guarda. */
const MIRADOS = 150
const TIPOS: Record<string, Capa['categoria'] | 'carpeta' | 'archivo'> = {
  video: 'video', foto: 'fotos', photo: 'fotos', audio: 'audio', documento: 'documentos', document: 'documentos', comprimido: 'comprimidos', archive: 'comprimidos',
  instalador: 'descargas', installer: 'descargas', copia: 'copias-seguridad', backup: 'copias-seguridad', maquina: 'maquinas-virtuales', vm: 'maquinas-virtuales',
  modelo: 'modelos-ia', model: 'modelos-ia', cache: 'caches', carpeta: 'carpeta', folder: 'carpeta', archivo: 'archivo', file: 'archivo',
}
const VEREDICTOS: Record<string, Capa['veredicto']> = { listo: 'listo', ready: 'listo', regenerable: 'regenerable', decide: 'decide-tu', 'decide-tu': 'decide-tu', 'you-decide': 'decide-tu', uso: 'en-uso', 'en-uso': 'en-uso', 'in-use': 'en-uso', protegido: 'protegido', protected: 'protegido' }

type Prueba = (c: Capa, ruta: string) => boolean

function limite(v: string, unidades: Record<string, number>): ((n: number) => boolean) | null {
  const m = /^(>=|<=|≥|≤|>|<)?([\d.,]+)([a-z]*)$/.exec(v)
  const u = m && unidades[m[3]!]
  if (!m || !u) return null
  const x = Number(m[2]!.replace(',', '.')) * u
  if (Number.isNaN(x)) return null
  const s = m[1] ?? '>='
  return s === '>' ? (n) => n > x : s === '<' ? (n) => n < x : s === '<=' || s === '≤' ? (n) => n <= x : (n) => n >= x
}

function filtro(texto: string): Prueba | null {
  const i = texto.indexOf(':')
  const v = plegar(texto.slice(i + 1))
  if (i < 0) return (c) => plegar(c.nombre.es).includes(v)
  const nombre = plegar(texto.slice(0, i))
  const clave = (Object.keys(CLAVES) as Clave[]).find((k) => CLAVES[k].some((x) => plegar(x) === nombre))
  if (!v) return null
  if (clave === 'ruta') return (_, ruta) => plegar(ruta).includes(v)
  if (clave === 'tamano') {
    const f = limite(v, { '': 1, b: 1, kb: 1e3, k: 1e3, mb: 1e6, m: 1e6, gb: 1e9, g: 1e9, tb: 1e12, t: 1e12 })
    return f && ((c) => f(c.enDisco))
  }
  if (clave === 'edad') {
    const f = limite(v, { d: DIA, s: 7 * DIA, w: 7 * DIA, m: 30.44 * DIA, a: 365.25 * DIA, y: 365.25 * DIA })
    return f && ((c) => f(AHORA - c.fecha))
  }
  if (clave === 'tipo') {
    const t = TIPOS[v]
    return t === 'carpeta' ? (c) => c.hijos > 0 : t === 'archivo' ? (c) => !c.hijos : t ? (c) => c.categoria === t : null
  }
  const j = clave === 'veredicto' && VEREDICTOS[v]
  return j ? (c) => c.veredicto === j : null
}

/** El resto del producto sobre el mismo disco de ejemplo. */
export class Simulador extends SimuladorDisco implements FuenteDatos {
  private hayCopias = false
  private minimoCopias = 0
  private pararCopias = false
  private copiasDetenidas = false
  private sinFotos = false
  /** En el navegador amplía él; las pruebas piden ver el mando de la app. */
  private seActualiza = ['actualizacion', 'al-dia', 'sin-red', 'firma'].includes(this.percance ?? '')
  version = async (): Promise<Version> => ({ actual: '0.1.0', actualizable: this.seActualiza })
  async buscarActualizacion(): Promise<Novedad | null> {
    if (this.percance === 'sin-red') throw { motivo: 'red', detalle: 'error sending request for url' } satisfies FalloActualizacion
    return this.percance === 'al-dia' ? null : { version: '0.2.0', notas: '- El mapa abre antes las carpetas con muchos archivos.\n- Corregido: el informe no contaba los enlaces duros.' }
  }
  async instalarActualizacion(avisar: (a: AvanceDescarga) => void): Promise<void> {
    for (let i = 1; i <= 10; i++) { avisar({ bytes: i * 8_400_000, total: 84_000_000 }); await new Promise((ok) => setTimeout(ok, 250)) }
    if (this.percance === 'firma') throw { motivo: 'firma', detalle: 'The signature verification failed' } satisfies FalloActualizacion
    location.reload()
  }
  ampliar = this.percance === 'ampliable' || this.seActualiza ? async (factor: number): Promise<void> => { document.documentElement.dataset.ampliado = String(factor) } : undefined

  /** Lo que se retira de una pieza: un proyecto, un juego, una caché. */
  private piezas(): Nodo[] {
    return this.zonaIds.flatMap((z) => this.nodos.get(z)!.hijos).flatMap((g) => {
      const n = this.nodos.get(g)!
      return n.hijos.length ? n.hijos.map((h) => this.nodos.get(h)!) : [n]
    }).filter((n) => !this.retirado(n.capa.id) && !(n.capa.padre !== null && this.retirado(n.capa.padre)))
  }

  async reunir(objetivo: number): Promise<Reunion> {
    const todas = this.piezas().map((n) => ({ capa: this.vigente(n.capa.id), n }))
    const suma = (v: { capa: Capa }[]) => v.reduce((t, x) => t + x.capa.recuperable, 0)
    const conHerramienta = this.percance === 'pegas' ? todas.filter((x) => x.n.semilla!.clase === 'contenedores') : []
    const libres = todas.filter((x) => (x.capa.veredicto === 'listo' || x.capa.veredicto === 'regenerable') && x.capa.recuperable > 0 && !x.capa.ignorada && !conHerramienta.includes(x))
    const coste = (x: (typeof todas)[number]): Coste => (x.capa.veredicto === 'listo' ? 'nada' : (COSTES[x.n.semilla!.clase] ?? 'trabajo'))
    const elegidos: Elegido[] = []
    let falta = objetivo
    for (const grado of GRADOS) {
      if (falta <= 0) break
      const v = libres.filter((x) => coste(x) === grado).sort((a, b) => b.capa.recuperable - a.capa.recuperable)
      let toma = v
      if (suma(v) > falta) {
        const justo = v.filter((x) => x.capa.recuperable >= falta).at(-1)
        toma = []
        if (justo) toma.push(justo)
        else for (const x of v) if (suma(toma) < falta) toma.push(x)
        // Fuera lo que no hace falta.
        for (const x of [...toma].reverse()) if (suma(toma) - x.capa.recuperable >= falta) toma.splice(toma.indexOf(x), 1)
      }
      falta -= suma(toma)
      elegidos.push(...toma.map((x) => ({ capa: x.capa, ruta: this.rutaDe(x.capa.id), coste: grado, porque: PORQUE[grado] })))
    }
    return { objetivo, reunido: objetivo - falta, esMaximo: elegidos.some((e) => e.capa.recuperableEsMaximo), elegidos,
      conHerramienta: suma(conHerramienta), personal: suma(todas.filter((x) => x.capa.veredicto === 'decide-tu')) }
  }

  private linaje(c: Capa): number[] {
    const v: number[] = []
    for (let p = c.padre; p !== null; p = this.nodos.get(p)!.capa.padre) v.push(p)
    return v
  }

  async buscar(q: Busqueda): Promise<Resultados> {
    const dudas: string[] = []
    const pruebas: Prueba[] = []
    let carpetas = false
    for (const t of trozos(q.texto)) {
      const no = !t.literal && t.texto.length > 1 && t.texto.startsWith('-')
      const x = no ? t.texto.slice(1) : t.texto
      const f = t.literal ? (c: Capa) => plegar(c.nombre.es).includes(plegar(x)) : filtro(x)
      if (!f) dudas.push(t.texto)
      else {
        carpetas ||= !no && (t.literal || !x.includes(':') || TIPOS[plegar(x.slice(x.indexOf(':') + 1))] === 'carpeta')
        pruebas.push(no ? (c, r) => !f(c, r) : f)
      }
    }
    if (!pruebas.length) return { total: 0, hallazgos: [], dudas }
    const v: Hallazgo[] = []
    const mirar = (id: number) => {
      if (this.retirado(id)) return
      const capa = this.vigente(id)
      const ruta = this.rutaDe(id)
      if (capa.enDisco > 0 && (carpetas || !capa.hijos) && pruebas.every((f) => f(capa, ruta))) v.push({ capa, lugar: ruta.slice(0, ruta.lastIndexOf('/')) || '/', linaje: this.linaje(capa) })
    }
    for (const n of this.nodos.values()) {
      if (n.capa.padre === null || this.linaje(n.capa).some((x) => this.retirado(x)) || this.retirado(n.capa.id)) continue
      mirar(n.capa.id)
      for (let r = 0; r < Math.min(MIRADOS, n.archivos); r++) mirar(n.baseArchivos + r)
    }
    const signo = q.desc ? -1 : 1
    v.sort((a, b) => signo * (q.orden === 'nombre' ? a.capa.nombre.es.localeCompare(b.capa.nombre.es) : a.capa[q.orden] - b.capa[q.orden]) || a.capa.id - b.capa.id)
    return { total: v.length, hallazgos: v.slice(q.desde, q.desde + q.cuantos), dudas }
  }

  async buscarCopias(minimo: number, avisar: (a: AvanceCopias) => void): Promise<Copias> {
    this.pararCopias = false
    const total = 214
    let hechos = 0
    while (hechos < total && !this.pararCopias) {
      avisar({ hechos, total, leido: hechos * 38e6 })
      if (this.percance !== 'copias-lentas' || hechos < 90) hechos += 30
      await new Promise((r) => setTimeout(r, 60))
    }
    this.copiasDetenidas = this.pararCopias
    this.hayCopias = true
    this.minimoCopias = minimo
    return (await this.copias())!
  }

  async cancelarCopias(): Promise<void> {
    this.pararCopias = true
  }

  async copias(): Promise<Copias | null> {
    if (!this.hayCopias) return null
    const grupos = new Map<number, GrupoCopias>()
    for (const [id, g] of this.gemelos) {
      const d = this.duenoDe(id)
      if (g.bytes < this.minimoCopias || this.retirado(id) || this.retirado(d.capa.id)) continue
      const x = grupos.get(g.grupo) ?? { id: g.grupo, bytes: g.bytes, copias: [] }
      x.copias.push({ capa: this.vigente(id), ruta: this.rutaDe(id) })
      grupos.set(g.grupo, x)
    }
    const v = [...grupos.values()].filter((g) => g.copias.length > 1).slice(0, this.copiasDetenidas ? 1 : undefined).sort((a, b) => b.bytes * (b.copias.length - 1) - a.bytes * (a.copias.length - 1))
    return { grupos: v, total: v.length, sobrante: v.reduce((t, g) => t + g.bytes * (g.copias.length - 1), 0), esMaximo: this.percance === 'pegas', revisados: 214, sinLeer: this.percance === 'pegas' ? 3 : 0, minimo: this.minimoCopias, cancelado: this.copiasDetenidas }
  }

  async planificarCopias(ids: number[]): Promise<Plan> {
    const c = await this.copias()
    for (const g of c?.grupos ?? []) if (g.copias.every((x) => ids.includes(x.capa.id))) throw { motivo: 'sin-copia', detalle: g.copias[0]!.ruta } satisfies Rechazo
    const plan = await this.planificar(ids)
    for (const e of plan.elementos) {
      const g = c!.grupos.find((x) => x.copias.some((y) => y.ruta === e.ruta))!
      const queda = g.copias.find((x) => !ids.includes(x.capa.id))!.ruta
      Object.assign(e, { categoria: 'duplicados', siSeBorra: { es: `Se queda otra copia idéntica en ${queda}.`, en: `Another identical copy stays in ${queda}.` }, recuperar: { es: 'Copiándola otra vez desde la que se queda.', en: 'By copying it again from the one that stays.' },
        evidencias: e.evidencias.map((x) => (x.tipo === 'copia-unica' ? { ...x, estado: 'a-favor' } : x)) })
    }
    return plan
  }

  async proyectos(): Promise<Proyecto[]> {
    const GIT: (EstadoGit | null)[] = [{ cambios: 0, subido: true }, { cambios: 7, subido: true }, { cambios: 0, subido: false }, null, { cambios: null, subido: null }]
    return this.piezas().filter((n) => n.semilla!.clase === 'dependencias' || n.semilla!.clase === 'compilacion').map((n, i): Proyecto => {
      const capa = this.vigente(n.capa.id)
      const f = FICHAS[n.semilla!.clase]
      const corte = n.ruta.lastIndexOf('/')
      return { id: i, nombre: capa.nombre.es, ruta: n.ruta.slice(0, corte), fecha: capa.fecha, propio: 3.1e6 * ((i * 7) % 11 + 1),
        artefactos: [{ capa, lugar: n.ruta.slice(corte + 1), recuperar: f.rec, coste: COSTES[n.semilla!.clase]! }], git: GIT[i % GIT.length]! }
    })
  }

  private get ocupado(): number {
    return this.zonaIds.reduce((t, z) => t + this.vigente(z).enDisco, 0)
  }

  async fotos(): Promise<Foto[]> {
    if (this.sinFotos || this.percance === 'primera-vez') return []
    return [6, 34, 95].map((dias, i) => ({ id: 3 - i, fecha: AHORA - dias * DIA, enDisco: Math.round(this.ocupado * (1 - dias / 1400)) }))
  }

  async comparar(id: number): Promise<Comparacion> {
    const antes = (await this.fotos()).find((f) => f.id === id)
    if (!antes) throw { motivo: 'otro', detalle: 'ese análisis ya no está guardado' } satisfies Rechazo
    const enDisco = this.ocupado
    const total = enDisco - antes.enDisco
    const v = this.piezas().filter((n) => n.capa.enDisco > 2e9)
    const PARTES = [0.52, 0.41, -0.24, 0.29, 0.21, -0.12, 0.1]
    const cambios = PARTES.flatMap((p, i): Cambio[] => {
      const n = v[(i * 5 + 1) % v.length]
      if (!n) return []
      const capa = this.vigente(n.capa.id)
      const diferencia = Math.round(total * p)
      return [{ ruta: this.rutaDe(n.capa.id), antes: i === 3 ? null : capa.enDisco - diferencia, ahora: capa.enDisco, diferencia, capa }]
    })
    if (total) cambios.push({ ruta: '/home/ana/Juegos/Bosque Profundo', antes: Math.round(total * 0.2), ahora: null, diferencia: -Math.round(total * 0.2), capa: null })
    cambios.sort((a, b) => Math.abs(b.diferencia) - Math.abs(a.diferencia))
    return { antes, enDisco, cambios, minimo: 50e6, resto: total - cambios.reduce((t, c) => t + c.diferencia, 0) }
  }

  async olvidarFotos(): Promise<void> {
    this.sinFotos = true
  }

  async ignorados(): Promise<Ignorado[]> {
    return [...this.callados].reverse().map(([id, fecha]) => ({ id, ruta: this.rutaDe(id), fecha }))
  }

  async ignorar(id: number): Promise<void> {
    this.callados.set(id, AHORA)
  }

  async noIgnorar(id: number): Promise<void> {
    this.callados.delete(id)
  }

  async informe(formato: FormatoInforme): Promise<string> {
    return `/home/ana/Descargas/diskspace-informe-2026-12-20.${formato}`
  }

  /** En el ejemplo no hay archivos que enseñar. */
  async abrirUbicacion(): Promise<void> {}
}
