use crate::{Capa, Veredicto};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Qué clase de sitio se puede analizar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
#[ts(export)]
pub enum TipoUbicacion {
    /// Carpeta personal.
    Personal,
    /// Un volumen entero.
    Volumen,
}

/// Un sitio que la interfaz puede pedir analizar, siempre por su `id`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Ubicacion {
    /// Identificador que envía la interfaz en lugar de la ruta.
    pub id: u32,
    /// Clase.
    pub tipo: TipoUbicacion,
    /// Ruta, solo para mostrar.
    pub ruta: String,
    /// Capacidad del volumen.
    pub total: u64,
    /// Espacio libre.
    pub libre: u64,
}

/// En qué momento está la sesión.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
#[ts(export)]
pub enum EstadoSesion {
    /// Aún no se ha analizado nada.
    Vacia,
    /// Leyendo el disco.
    Analizando,
    /// Lectura detenida a petición.
    Pausada,
    /// Buscando qué usa cada cosa.
    Comprobando,
    /// Hay un resultado.
    Lista,
}

/// Lo leído hasta ahora. Sin porcentaje: no se puede calcular.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Avance {
    /// Elementos leídos.
    pub elementos: u64,
    /// Espacio encontrado.
    pub en_disco: u64,
    /// Carpetas que no se han podido leer.
    pub problemas: u32,
    /// Carpeta en curso, solo para mostrar.
    pub zona: String,
    /// Tiempo transcurrido.
    pub milisegundos: u32,
}

/// Un testigo con sus capas mayores.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ZonaVista {
    /// El testigo.
    pub zona: Capa,
    /// Sus capas, de mayor a menor.
    pub mayores: Vec<Capa>,
}

/// Mensaje durante el análisis.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Parcial {
    /// En qué momento está.
    pub estado: EstadoSesion,
    /// Cifras.
    pub avance: Avance,
    /// Testigos provisionales; `None` si no han cambiado.
    pub zonas: Option<Vec<ZonaVista>>,
}

/// Cómo terminó el análisis.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Resumen {
    /// Se detuvo antes de acabar.
    pub cancelado: bool,
    /// El disco dejó de estar disponible a mitad.
    pub desconectado: bool,
    /// Ubicaciones que no se pudieron leer.
    pub problemas: u32,
    /// De ellas, por falta de permiso.
    pub sin_permiso: u32,
    /// Algunas de esas ubicaciones, solo para mostrar.
    pub ejemplos: Vec<String>,
    /// Cifras finales.
    pub avance: Avance,
}

/// Columna por la que se ordena.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
#[allow(missing_docs)]
pub enum Orden {
    EnDisco,
    Recuperable,
    Fecha,
    Nombre,
    Elementos,
}

/// Qué parte de una lista se pide.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Consulta {
    /// Orden.
    pub orden: Orden,
    /// De mayor a menor.
    pub desc: bool,
    /// Primera posición.
    pub desde: u32,
    /// Cuántas.
    pub cuantos: u32,
    /// Solo este veredicto.
    #[ts(optional = nullable)]
    pub veredicto: Option<Veredicto>,
}

/// Parte de una lista.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Pagina {
    /// Cuántas hay en total.
    pub total: u32,
    /// Las pedidas.
    pub capas: Vec<Capa>,
}
