import type { Veredicto } from './disco'
import crudo from './generado.json'

export interface Regla {
  id: string; grupo: 'desarrollo' | 'sistema'; app: string; categoria: string; veredicto: Veredicto; fuente: string | null; cita: string | null; verificada: boolean
  sistemas: string[]; rutas: { s: string; ruta: string }[]; carpeta: string | null; vecinos: string[]; dentro: string[]; extensiones: string[]
  frenos: { open_handles?: boolean; modified_within_minutes?: number; active_days?: number; lockfiles?: string[] }; orden: string | null
  nombre: string; que: string; siBorro: string; recuperar: string; quien: string
}
export interface Datos {
  version: string; reglas: Regla[]; cambios: { titulo: string; puntos: string[] }[]; pendiente: { titulo: string; puntos: string[] }[]
  terminal: { orden: string; salida: string; codigo: number }[]
  actividad: { cambios: { huella: string; fecha: string; texto: string }[]; versiones: { nombre: string; fecha: string; direccion: string; archivos: { nombre: string; mb: number; direccion: string }[] }[] }
}
export const datos = crudo as unknown as Datos
/** Si ya hay una versión que se pueda descargar. Lo rellena `scripts/actividad.mjs`. */
export const publicada = datos.actividad.versiones[0] ?? null
export const descarga = (final: string) => publicada?.archivos.find((a) => a.nombre.endsWith(final)) ?? null
