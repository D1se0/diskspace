import type { AvanceDescarga } from '../contrato/AvanceDescarga'
import type { AvanceCopias } from '../contrato/AvanceCopias'
import type { AvanceOperacion } from '../contrato/AvanceOperacion'
import type { Busqueda } from '../contrato/Busqueda'
import type { Capa } from '../contrato/Capa'
import type { Comparacion } from '../contrato/Comparacion'
import type { Consulta } from '../contrato/Consulta'
import type { Copias } from '../contrato/Copias'
import type { Disco } from '../contrato/Disco'
import type { EstadoRegistro } from '../contrato/EstadoRegistro'
import type { Ficha } from '../contrato/Ficha'
import type { FormatoInforme } from '../contrato/FormatoInforme'
import type { Foto } from '../contrato/Foto'
import type { Ignorado } from '../contrato/Ignorado'
import type { Liberacion } from '../contrato/Liberacion'
import type { ModoLimpieza } from '../contrato/ModoLimpieza'
import type { Novedad } from '../contrato/Novedad'
import type { Operacion } from '../contrato/Operacion'
import type { Orden } from '../contrato/Orden'
import type { Pagina } from '../contrato/Pagina'
import type { Parcial } from '../contrato/Parcial'
import type { Plan } from '../contrato/Plan'
import type { Proyecto } from '../contrato/Proyecto'
import type { Resultados } from '../contrato/Resultados'
import type { Resumen } from '../contrato/Resumen'
import type { Reunion } from '../contrato/Reunion'
import type { Ubicacion } from '../contrato/Ubicacion'
import type { Version } from '../contrato/Version'
import type { ZonaVista } from '../contrato/ZonaVista'

export type { Consulta, Orden, Pagina }

/** Lo que la interfaz sabe pedir. Nunca envía rutas: solo identificadores. */
export interface FuenteDatos {
  readonly simulada: boolean
  /** Momento desde el que se cuentan las antigüedades mientras no hay resultado. */
  ahora(): number
  ubicaciones(): Promise<Ubicacion[]>
  analizar(ubicacion: number, avisar: (p: Parcial) => void): Promise<Resumen>
  pausar(si: boolean): Promise<void>
  cancelar(): Promise<void>
  /** `null` si aún no hay resultado. */
  disco(): Promise<Disco | null>
  /** Testigos con sus capas mayores. */
  zonas(): Promise<ZonaVista[]>
  /** Hijos de una capa. `RAIZ` devuelve las capas de todas las zonas. */
  hijos(id: number, consulta: Consulta): Promise<Pagina>
  ficha(id: number): Promise<Ficha | null>
  /** Capas listas para retirar, al nivel más alto posible. */
  propuesta(): Promise<Capa[]>
  /** Abre el registro y cuenta lo que ha encontrado. Sin registro no se retira nada. */
  registro(): Promise<EstadoRegistro>
  /** Prepara un plan. No cambia nada. Los fallos llegan como `Rechazo`. */
  planificar(ids: number[]): Promise<Plan>
  ejecutar(plan: number, modo: ModoLimpieza, elegidos: number[], personales: boolean, avisar: (a: AvanceOperacion) => void): Promise<Operacion>
  /** Detiene la operación en marcha antes del siguiente elemento. */
  detener(): Promise<void>
  /** Devuelve elementos del historial a su sitio, sin sobrescribir. */
  restaurar(ids: number[], otroNombre: boolean, avisar: (a: AvanceOperacion) => void): Promise<Operacion[]>
  /** Borra para siempre lo que Diskspace envió a la papelera. */
  vaciar(ids: number[], avisar: (a: AvanceOperacion) => void): Promise<Operacion[]>
  historial(): Promise<Operacion[]>
  /** Guarda el historial en Descargas y devuelve dónde. */
  exportar(csv: boolean): Promise<string>
  /** Qué retirar para liberar una cantidad, en bytes. */
  reunir(objetivo: number): Promise<Reunion | null>
  buscar(busqueda: Busqueda): Promise<Resultados>
  /** Lee y compara archivos desde `minimo` bytes. No cambia nada. */
  buscarCopias(minimo: number, avisar: (a: AvanceCopias) => void): Promise<Copias>
  cancelarCopias(): Promise<void>
  /** Los duplicados de la última búsqueda; `null` si no hay. */
  copias(): Promise<Copias | null>
  /** El núcleo rechaza el plan si de algún grupo no quedaría ninguna copia. */
  planificarCopias(ids: number[]): Promise<Plan>
  proyectos(): Promise<Proyecto[]>
  /** Análisis anteriores de la misma ubicación, del más reciente al más antiguo. */
  fotos(): Promise<Foto[]>
  comparar(foto: number): Promise<Comparacion>
  olvidarFotos(): Promise<void>
  ignorados(): Promise<Ignorado[]>
  /** Quita el bloqueo por uso o dependencias, tras pedir que se cierren los programas de `cerrar`. No borra nada. */
  liberar(capa: number, cerrar: number[]): Promise<Liberacion>
  /** Deja de sugerir una capa. */
  ignorar(capa: number): Promise<void>
  noIgnorar(ignorado: number): Promise<void>
  /** Guarda el informe en Descargas y devuelve dónde. */
  informe(formato: FormatoInforme, ocultar: boolean, ingles: boolean): Promise<string>
  /** Amplía toda la interfaz. En el navegador no existe: ya lo hace él. */
  ampliar?(factor: number): Promise<void>
  version(): Promise<Version>
  /** Única petición que sale a la red. `null` si no hay nada más nuevo. Los fallos llegan como `FalloActualizacion`. */
  buscarActualizacion(): Promise<Novedad | null>
  /** Descarga, comprueba la firma, instala y reinicia: si va bien, no vuelve. */
  instalarActualizacion(avisar: (a: AvanceDescarga) => void): Promise<void>
  /** Enseña la capa en el explorador de archivos del sistema. */
  abrirUbicacion(capa: number): Promise<void>
}

export const RAIZ = 0
