import type { Mineral, Veredicto } from './disco'
import { VEREDICTOS } from './disco'

export type Estado = 'favor' | 'contra' | 'duda' | null
export type Prueba = 'proteccion' | 'abierto' | 'propietario' | 'referencia' | 'proyecto-activo' | 'regenerable' | 'nube' | 'copia-unica' | 'antiguedad'
/** Las nueve comprobaciones, con las frases exactas de la app. */
export const PRUEBAS: { id: Prueba; nombre: string; favor: string; contra: string; duda: string }[] = [
  { id: 'proteccion', nombre: 'Protección', favor: 'Fuera de las rutas protegidas', contra: 'Está en una ruta protegida', duda: 'No sé si la ruta está protegida' },
  { id: 'abierto', nombre: 'Abierto', favor: 'No he encontrado procesos que lo tengan abierto', contra: 'Un proceso lo tiene abierto', duda: 'No pude ver si está abierto' },
  { id: 'propietario', nombre: 'Propietario', favor: 'No pertenece a ninguna aplicación instalada', contra: 'Pertenece a una aplicación instalada', duda: 'No pude averiguar a quién pertenece' },
  { id: 'referencia', nombre: 'Referencias', favor: 'No he encontrado nada que dependa de esto', contra: 'Algo depende de esto', duda: 'No pude revisar todas las referencias' },
  { id: 'proyecto-activo', nombre: 'Proyecto', favor: 'El proyecto lleva tiempo sin cambios', contra: 'El proyecto está activo', duda: 'No pude leer el estado del proyecto' },
  { id: 'regenerable', nombre: 'Se rehace', favor: 'Existe una forma conocida de volver a crearlo', contra: 'No se puede volver a crear', duda: 'No sé si se puede volver a crear' },
  { id: 'nube', nombre: 'Nube', favor: 'No está sincronizado', contra: 'Está sincronizado con la nube', duda: 'No sé si está sincronizado' },
  { id: 'copia-unica', nombre: 'Copias', favor: 'Hay otra copia', contra: 'No he encontrado otra copia', duda: 'No pude buscar otras copias' },
  { id: 'antiguedad', nombre: 'Antigüedad', favor: 'No ha cambiado en mucho tiempo', contra: 'Ha cambiado hace poco', duda: 'La fecha no es fiable' },
]
/** El veredicto más favorable que admite cada resultado. Traducido de `diskspace-core`. */
export function minimo(p: Prueba, e: Estado): Veredicto {
  if (e === null || e === 'favor') return 'listo'
  if (p === 'proteccion') return 'protegido'
  if (e === 'duda') return p === 'antiguedad' ? 'listo' : 'regenerable'
  return p === 'regenerable' || p === 'nube' || p === 'copia-unica' ? 'decide-tu' : 'en-uso'
}
export const peor = (a: Veredicto, b: Veredicto): Veredicto => (VEREDICTOS.indexOf(a) >= VEREDICTOS.indexOf(b) ? a : b)

export interface Candidato { nombre: string; ruta: string; mineral: Mineral; regla: Veredicto | null; resultados: Partial<Record<Prueba, Estado>>; final: string }
export const CANDIDATOS: Candidato[] = [
  { nombre: 'Caché de npm', ruta: '~/.npm/_cacache', mineral: 'azufre', regla: 'listo', resultados: { proteccion: 'favor', abierto: 'favor', referencia: 'favor', regenerable: 'favor' }, final: 'Todo a favor y una regla verificada. Solo así algo sale como «Listo».' },
  { nombre: 'Dependencias de un proyecto en marcha', ruta: '~/p/tienda/node_modules', mineral: 'malaquita', regla: 'regenerable', resultados: { proteccion: 'favor', abierto: 'favor', referencia: 'favor', 'proyecto-activo': 'contra', regenerable: 'favor' }, final: 'Se puede rehacer, pero has tocado ese proyecto esta semana. Se queda.' },
  { nombre: 'Tu clave SSH', ruta: '~/.ssh', mineral: 'turquesa', regla: null, resultados: { proteccion: 'contra' }, final: 'Guarda claves. No sigue cayendo: Diskspace no lo borra nunca.' },
  { nombre: 'Vídeo del viaje', ruta: '~/Vídeos/viaje.mp4', mineral: 'amatista', regla: null, resultados: { proteccion: 'favor', abierto: 'favor', referencia: 'favor', regenerable: 'contra', 'copia-unica': 'contra', antiguedad: 'favor' }, final: 'Lleva años sin cambiar, y aun así es tuyo y es único. Decides tú.' },
  { nombre: 'Carpeta que nadie reconoce', ruta: '~/datos-raros', mineral: 'basalto', regla: null, resultados: { proteccion: 'favor', abierto: 'duda', propietario: 'duda', referencia: 'favor', regenerable: 'duda' }, final: 'Sin una regla que la reconozca nunca sale como «Listo». Desconocido no equivale a seguro.' },
  { nombre: 'Caché en uso', ruta: '~/.cache/pip', mineral: 'azufre', regla: 'listo', resultados: { proteccion: 'favor', abierto: 'contra', referencia: 'favor', regenerable: 'favor' }, final: 'La regla decía «Listo», pero un programa la tiene abierta. Un solo resultado en contra basta.' },
]
