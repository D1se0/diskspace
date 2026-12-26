use crate::{Evidencia, Veredicto};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Categorías mínimas del catálogo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
#[ts(export)]
#[allow(missing_docs)]
pub enum Categoria {
    Sistema,
    Aplicaciones,
    DatosApps,
    Caches,
    Temporales,
    Registros,
    ActualizacionesAntiguas,
    Papelera,
    Descargas,
    Documentos,
    Fotos,
    Video,
    Audio,
    Comprimidos,
    CopiasSeguridad,
    MaquinasVirtuales,
    Contenedores,
    DependenciasDesarrollo,
    ArtefactosCompilacion,
    Juegos,
    ModelosIa,
    BasesDatos,
    Correo,
    Nube,
    Duplicados,
    Desconocido,
}

/// Zona del disco a la que corresponde un testigo del mapa.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
#[ts(export)]
#[allow(missing_docs)]
pub enum Zona {
    Desarrollo,
    FotosVideo,
    Aplicaciones,
    Sistema,
    Juegos,
    Descargas,
    Documentos,
}

/// Qué fecha se usa para la antigüedad. La interfaz siempre la nombra.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
#[ts(export)]
pub enum OrigenFecha {
    /// Fecha de creación.
    Creacion,
    /// Última modificación.
    Modificacion,
    /// Último acceso; a menudo impreciso.
    Acceso,
}

/// Un texto en los idiomas de la app.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Textos {
    /// Español.
    pub es: String,
    /// Inglés.
    pub en: String,
}

/// Estado del volumen analizado.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Disco {
    /// Nombre visible.
    pub nombre: Textos,
    /// Capacidad en bytes.
    pub total: u64,
    /// Bytes libres según el sistema.
    pub libre: u64,
    /// Bytes que no se pudieron leer o reserva el sistema.
    pub no_accesible: u64,
    /// Momento del análisis, en milisegundos desde 1970.
    pub analizado: i64,
}

/// Un conjunto de elementos con significado propio dentro del árbol.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Capa {
    /// Identificador opaco; la interfaz nunca envía rutas.
    pub id: u32,
    /// Capa que la contiene, si hay.
    pub padre: Option<u32>,
    /// Testigo al que pertenece.
    pub zona: Zona,
    /// Nombre en lenguaje normal o nombre de archivo ya saneado.
    pub nombre: Textos,
    /// Categoría.
    pub categoria: Categoria,
    /// Veredicto; el más prudente de lo que contiene.
    pub veredicto: Veredicto,
    /// Espacio ocupado en disco.
    pub en_disco: u64,
    /// Tamaño que declaran los archivos.
    pub logico: u64,
    /// Espacio que se liberaría.
    pub recuperable: u64,
    /// `true` si `recuperable` es un máximo y no una estimación firme.
    pub recuperable_es_maximo: bool,
    /// Número de archivos.
    pub elementos: u32,
    /// Fecha representativa, en milisegundos desde 1970.
    pub fecha: i64,
    /// A qué corresponde `fecha`.
    pub origen_fecha: OrigenFecha,
    /// Hay evidencias que no se pudieron comprobar.
    pub sin_comprobar: bool,
    /// Número de hijos directos.
    pub hijos: u32,
    /// La persona ha pedido no volver a sugerirla.
    pub ignorada: bool,
}

/// Respuesta a las cinco preguntas sobre una capa.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Ficha {
    /// Ruta saneada, solo para mostrar.
    pub ruta: String,
    /// Qué es.
    pub que_es: Textos,
    /// Quién lo creó y quién lo usa.
    pub propietario: Textos,
    /// Qué pasa si se borra.
    pub si_se_borra: Textos,
    /// Cómo se recupera y a qué coste.
    pub recuperar: Textos,
    /// Veredicto con lo que se ha comprobado al abrir la ficha: nunca mejor
    /// que el de la capa.
    pub veredicto: Veredicto,
    /// Lo comprobado, incluido lo no comprobable.
    pub evidencias: Vec<Evidencia>,
    /// Documentación oficial que respalda la identificación.
    pub fuente: Option<String>,
    /// Orden oficial que lo limpia, solo para mostrar.
    pub herramienta: Option<String>,
    /// La persona ha quitado el bloqueo por uso o dependencias.
    pub liberada: bool,
}

/// Un programa que tiene abierto algo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Programa {
    /// Número del proceso.
    pub id: u32,
    /// Nombre visible.
    pub nombre: String,
    /// Se le puede pedir que se cierre.
    pub cerrable: bool,
}

/// Qué ha pasado al quitar un bloqueo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Liberacion {
    /// Ya se puede retirar.
    pub liberada: bool,
    /// Programas que aún lo tienen abierto.
    pub abiertos: Vec<Programa>,
}
