import type { ReactElement } from 'react'
import { HojaDeRuta, Perdido } from './paginas/HojaDeRuta'
import { Manual } from './paginas/Manual'
import { Portada } from './paginas/Portada'
import { Reglas } from './paginas/Reglas'

export interface Ruta { pagina: string; archivo: string; titulo: string; descripcion: string; ver: () => ReactElement }
export const RUTAS: Ruta[] = [
  { pagina: 'portada', archivo: 'index.html', titulo: 'Diskspace: mira qué llena tu disco y retíralo sin miedo', descripcion: 'Diskspace corta tu disco en capas, explica qué es cada una y ayuda a liberar espacio sin romper nada. Para Linux y Windows.', ver: () => <Portada /> },
  { pagina: 'manual', archivo: 'manual/index.html', titulo: 'Manual de Diskspace', descripcion: 'Instalar, leer el mapa, retirar y deshacer, buscar, y las 15 órdenes de terminal con todos sus parámetros.', ver: () => <Manual /> },
  { pagina: 'reglas', archivo: 'reglas/index.html', titulo: 'Reglas de Diskspace', descripcion: 'Todas las reglas con las que Diskspace reconoce qué es cada carpeta, con su documentación oficial.', ver: () => <Reglas /> },
  { pagina: 'ruta', archivo: 'hoja-de-ruta/index.html', titulo: 'Hoja de ruta de Diskspace', descripcion: 'Qué viene después, qué está hecho, los cambios de cada versión y lo que falta por comprobar.', ver: () => <HojaDeRuta /> },
  { pagina: '404', archivo: '404.html', titulo: 'No encontrado · Diskspace', descripcion: 'Esta página no existe.', ver: () => <Perdido /> },
]
