import { StrictMode } from 'react'
import { createRoot, hydrateRoot } from 'react-dom/client'
import './estilo.css'
import { testigo } from './motor/testigo'
import { RUTAS } from './rutas'

const raiz = document.getElementById('raiz')!
const pagina = document.documentElement.dataset.pagina
const ruta = RUTAS.find((r) => r.pagina === pagina) ?? RUTAS.find((r) => location.pathname.endsWith(r.archivo.replace('index.html', '')) && r.archivo !== 'index.html') ?? RUTAS[0]!
const app = <StrictMode>{ruta.ver()}</StrictMode>
if (raiz.firstElementChild) hydrateRoot(raiz, app)
else createRoot(raiz).render(app)
Object.assign(window, { lista: true, testigo })
