import { Channel, invoke } from '@tauri-apps/api/core'
import type { AvanceCopias } from '../contrato/AvanceCopias'
import type { AvanceDescarga } from '../contrato/AvanceDescarga'
import type { AvanceOperacion } from '../contrato/AvanceOperacion'
import type { Parcial } from '../contrato/Parcial'
import type { Resumen } from '../contrato/Resumen'
import type { Consulta, FuenteDatos } from './fuente'

const avances = (f: (a: AvanceOperacion) => void) => new Channel<AvanceOperacion>(f)

/** El núcleo de Rust. */
export class FuenteRust implements FuenteDatos {
  readonly simulada = false
  ahora = () => Date.now()
  ubicaciones: FuenteDatos['ubicaciones'] = () => invoke('ubicaciones')
  analizar(ubicacion: number, avisar: (p: Parcial) => void): Promise<Resumen> {
    return invoke('analizar', { ubicacion, avisos: new Channel<Parcial>(avisar) })
  }
  pausar: FuenteDatos['pausar'] = (si) => invoke('pausar', { si })
  cancelar: FuenteDatos['cancelar'] = () => invoke('cancelar')
  disco: FuenteDatos['disco'] = () => invoke('disco')
  zonas: FuenteDatos['zonas'] = () => invoke('zonas')
  hijos: FuenteDatos['hijos'] = (id, consulta: Consulta) => invoke('hijos', { id, consulta })
  ficha: FuenteDatos['ficha'] = (id) => invoke('ficha', { id })
  propuesta: FuenteDatos['propuesta'] = () => invoke('propuesta')
  registro: FuenteDatos['registro'] = () => invoke('registro')
  planificar: FuenteDatos['planificar'] = (ids) => invoke('planificar', { ids })
  ejecutar: FuenteDatos['ejecutar'] = (plan, modo, elegidos, personales, avisar) => invoke('ejecutar', { plan, modo, elegidos, personales, avisos: avances(avisar) })
  detener: FuenteDatos['detener'] = () => invoke('detener')
  restaurar: FuenteDatos['restaurar'] = (ids, otroNombre, avisar) => invoke('restaurar', { ids, otroNombre, avisos: avances(avisar) })
  vaciar: FuenteDatos['vaciar'] = (ids, avisar) => invoke('vaciar', { ids, avisos: avances(avisar) })
  historial: FuenteDatos['historial'] = () => invoke('historial')
  exportar: FuenteDatos['exportar'] = (csv) => invoke('exportar', { csv })
  reunir: FuenteDatos['reunir'] = (objetivo) => invoke('reunir', { objetivo })
  buscar: FuenteDatos['buscar'] = (busqueda) => invoke('buscar', { busqueda })
  buscarCopias: FuenteDatos['buscarCopias'] = (minimo, avisar) => invoke('buscar_copias', { minimo, avisos: new Channel<AvanceCopias>(avisar) })
  cancelarCopias: FuenteDatos['cancelarCopias'] = () => invoke('cancelar_copias')
  copias: FuenteDatos['copias'] = () => invoke('copias')
  planificarCopias: FuenteDatos['planificarCopias'] = (ids) => invoke('planificar_copias', { ids })
  proyectos: FuenteDatos['proyectos'] = () => invoke('proyectos')
  fotos: FuenteDatos['fotos'] = () => invoke('fotos')
  comparar: FuenteDatos['comparar'] = (id) => invoke('comparar', { id })
  olvidarFotos: FuenteDatos['olvidarFotos'] = () => invoke('olvidar_fotos')
  ignorados: FuenteDatos['ignorados'] = () => invoke('ignorados')
  liberar: FuenteDatos['liberar'] = (id, cerrar) => invoke('liberar', { id, cerrar })
  ignorar: FuenteDatos['ignorar'] = (id) => invoke('ignorar', { id })
  noIgnorar: FuenteDatos['noIgnorar'] = (id) => invoke('no_ignorar', { id })
  informe: FuenteDatos['informe'] = (formato, ocultar, ingles) => invoke('informe', { formato, ocultar, ingles })
  ampliar = (factor: number): Promise<void> => invoke('ampliar', { factor })
  version: FuenteDatos['version'] = () => invoke('version')
  buscarActualizacion: FuenteDatos['buscarActualizacion'] = () => invoke('buscar_actualizacion')
  instalarActualizacion: FuenteDatos['instalarActualizacion'] = (avisar) => invoke('instalar_actualizacion', { avisos: new Channel<AvanceDescarga>(avisar) })
  abrirUbicacion: FuenteDatos['abrirUbicacion'] = (id) => invoke('abrir_ubicacion', { id })
}
