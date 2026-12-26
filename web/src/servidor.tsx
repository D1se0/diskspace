import { StrictMode } from 'react'
import { renderToString } from 'react-dom/server'
import { RUTAS } from './rutas'

export const rutas = RUTAS.map(({ pagina, archivo, titulo, descripcion }) => ({ pagina, archivo, titulo, descripcion }))
export const pintar = (pagina: string): string => renderToString(<StrictMode>{RUTAS.find((r) => r.pagina === pagina)!.ver()}</StrictMode>)
