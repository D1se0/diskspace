import type { Categoria } from '../contrato/Categoria'

export const MINERALES = {
  azurita: '#2F62B5', malaquita: '#1E8263', azufre: '#D9B81C', amatista: '#7A5AA6',
  cobre: '#B4693A', turquesa: '#2E9AA0', basalto: '#5A666B',
} as const
export type Mineral = keyof typeof MINERALES

const DE: Record<Categoria, Mineral> = {
  sistema: 'basalto', desconocido: 'basalto', duplicados: 'basalto', papelera: 'basalto',
  aplicaciones: 'azurita', 'datos-apps': 'azurita', juegos: 'azurita',
  'dependencias-desarrollo': 'malaquita', 'artefactos-compilacion': 'malaquita', contenedores: 'malaquita', 'modelos-ia': 'malaquita', 'bases-datos': 'malaquita',
  caches: 'azufre', temporales: 'azufre', registros: 'azufre', 'actualizaciones-antiguas': 'azufre',
  fotos: 'amatista', video: 'amatista', audio: 'amatista',
  descargas: 'cobre', comprimidos: 'cobre', 'copias-seguridad': 'cobre', 'maquinas-virtuales': 'cobre',
  documentos: 'turquesa', correo: 'turquesa', nube: 'turquesa',
}
export const mineralDe = (c: Categoria): Mineral => DE[c]
