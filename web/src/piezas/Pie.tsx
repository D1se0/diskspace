import { datos, publicada } from '../datos/indice'
import { almacen } from '../motor/escenas'
import { BASE, Estrato, REPO, REPO_WEB, Titulo } from './base'

export function Pie() {
  return (
    <footer>
      <Estrato id="fondo" nombre="El fondo" tono="basalto" clase="pie-pagina" pose={almacen}>
        <Titulo>Has llegado a la roca</Titulo>
        <p className="entrada">Diskspace es software libre, con licencia MIT o Apache 2.0. Todo se procesa en tu equipo: sin cuentas, sin anuncios y sin telemetría.</p>
        <div className="hueco" data-hueco="" aria-hidden="true" />
        <div className="enlaces">
          <a href={`${BASE}manual/#instalar`}>Instalar</a><a href={`${BASE}manual/`}>Manual</a><a href={`${BASE}reglas/`}>Reglas</a><a href={`${BASE}hoja-de-ruta/`}>Hoja de ruta</a><a href={REPO}>Código</a><a href={REPO_WEB}>Código de esta web</a>
        </div>
        <p className="tenue" style={{ marginTop: 18 }}>Versión {datos.version}{!publicada && ', sin publicar'}. Probada en Linux y Windows 11. En macOS no se ha probado: no la uses allí todavía.</p>
      </Estrato>
    </footer>
  )
}
