import type { AvanceDescarga } from './contrato/AvanceDescarga'
import type { FalloActualizacion } from './contrato/FalloActualizacion'
import type { MotivoActualizacion } from './contrato/MotivoActualizacion'
import type { Novedad } from './contrato/Novedad'
import type { Version } from './contrato/Version'
import type { FuenteDatos } from './datos/fuente'

const DIA = 86_400_000
const motivoDe = (e: unknown): MotivoActualizacion => (e as Partial<FalloActualizacion> | null)?.motivo ?? 'instalar'

/** ¿Toca preguntar si hay versión nueva? Como mucho, una vez al día. */
export const toca = (activa: boolean, ultima: number, ahora: number): boolean => activa && !(ahora - ultima < DIA && ahora >= ultima)

/** La versión en marcha y, si la hay, la nueva. */
export class Actualizacion {
  version = $state.raw<Version | null>(null)
  novedad = $state.raw<Novedad | null>(null)
  alAbrir = $state(localStorage.getItem('actualizar') !== 'no')
  buscando = $state(false)
  /** Se buscó a mano y no había nada. */
  alDia = $state(false)
  avance = $state.raw<AvanceDescarga | null>(null)
  instalando = $state(false)
  fallo = $state<MotivoActualizacion | null>(null)

  constructor(private fuente: FuenteDatos) {}

  async iniciar(): Promise<void> {
    this.version = await this.fuente.version()
    if (!this.version.actualizable || !toca(this.alAbrir, Number(localStorage.getItem('actualizacion-mirada')), Date.now())) return
    await this.buscar()
    // Nadie lo ha pedido: que no haya red no es noticia.
    this.fallo = null
    this.alDia = false
  }

  elegir(si: boolean): void {
    this.alAbrir = si
    localStorage.setItem('actualizar', si ? 'si' : 'no')
  }

  async buscar(): Promise<void> {
    if (this.buscando || this.instalando) return
    Object.assign(this, { buscando: true, fallo: null, alDia: false })
    try {
      this.novedad = await this.fuente.buscarActualizacion()
      this.alDia = !this.novedad
      localStorage.setItem('actualizacion-mirada', String(Date.now()))
    } catch (e) {
      this.fallo = motivoDe(e)
    }
    this.buscando = false
  }

  /** Si va bien no vuelve: la app se reinicia. */
  async instalar(): Promise<void> {
    if (this.instalando) return
    Object.assign(this, { instalando: true, fallo: null, avance: null })
    try {
      await this.fuente.instalarActualizacion((a) => (this.avance = a))
    } catch (e) {
      this.fallo = motivoDe(e)
    }
    this.instalando = false
  }
}
