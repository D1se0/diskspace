use crate::{Capa, Orden, Textos};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Qué cuesta volver a tener algo después de retirarlo, de menos a más.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
#[ts(export)]
pub enum Coste {
    /// No hay que hacer nada para seguir igual.
    Nada,
    /// Hay que volver a descargarlo.
    Descarga,
    /// Hay que volver a generarlo: tiempo de procesador.
    Trabajo,
    /// Descargas grandes o preparación manual.
    Mucho,
}

/// Una pieza de la propuesta para llegar a una cantidad.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Elegido {
    /// La capa.
    pub capa: Capa,
    /// Ruta, solo para mostrar.
    pub ruta: String,
    /// Coste de recuperarla.
    pub coste: Coste,
    /// Por qué está en la propuesta.
    pub porque: Textos,
}

/// Lo que se propone para liberar una cantidad.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Reunion {
    /// Bytes pedidos.
    pub objetivo: u64,
    /// Bytes reunidos.
    pub reunido: u64,
    /// `reunido` es un máximo.
    pub es_maximo: bool,
    /// Lo elegido, de menor a mayor riesgo y coste.
    pub elegidos: Vec<Elegido>,
    /// Bytes que solo limpia su propio programa. No están en la propuesta.
    pub con_herramienta: u64,
    /// Bytes que solo puede decidir la persona. No están en la propuesta.
    pub personal: u64,
}

/// Búsqueda en todo lo analizado.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Busqueda {
    /// Palabras y filtros, como `tipo:video tamaño:>1GB edad:>6m`.
    pub texto: String,
    /// Orden.
    pub orden: Orden,
    /// De mayor a menor.
    pub desc: bool,
    /// Primera posición.
    pub desde: u32,
    /// Cuántos.
    pub cuantos: u32,
}

/// Algo encontrado.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Hallazgo {
    /// La capa.
    pub capa: Capa,
    /// Carpeta que lo contiene, solo para mostrar.
    pub lugar: String,
    /// Capas que lo contienen, de dentro afuera.
    pub linaje: Vec<u32>,
}

/// Una página de resultados.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Resultados {
    /// Cuántos hay en total.
    pub total: u32,
    /// Los pedidos.
    pub hallazgos: Vec<Hallazgo>,
    /// Filtros que no se han entendido y no se han aplicado.
    pub dudas: Vec<String>,
}

/// Una de las copias de un archivo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Copia {
    /// La capa.
    pub capa: Capa,
    /// Ruta, solo para mostrar.
    pub ruta: String,
}

/// Archivos con el mismo contenido.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct GrupoCopias {
    /// Identificador en esta búsqueda.
    pub id: u32,
    /// Lo que mide cada una.
    pub bytes: u64,
    /// Las copias. La primera es la que se sugiere conservar.
    pub copias: Vec<Copia>,
}

/// Resultado de buscar copias.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Copias {
    /// Grupos, de más a menos espacio repetido.
    pub grupos: Vec<GrupoCopias>,
    /// Cuántos grupos hay; puede haber más de los que se envían.
    pub total: u32,
    /// Lo que se recuperaría dejando una copia de cada.
    pub sobrante: u64,
    /// `sobrante` es un máximo: el disco puede compartir bloques entre copias.
    pub es_maximo: bool,
    /// Archivos comparados.
    pub revisados: u32,
    /// Archivos que no se pudieron leer.
    pub sin_leer: u32,
    /// Tamaño mínimo que se ha mirado.
    pub minimo: u64,
    /// Se detuvo antes de acabar.
    pub cancelado: bool,
}

/// Avance de la búsqueda de copias.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AvanceCopias {
    /// Archivos ya leídos.
    pub hechos: u32,
    /// Archivos que coinciden en tamaño con otro.
    pub total: u32,
    /// Bytes leídos.
    pub leido: u64,
}

/// Estado de un repositorio, leído sin ejecutar Git.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EstadoGit {
    /// Archivos con cambios sin confirmar; `None` si no se pudo leer.
    pub cambios: Option<u32>,
    /// La rama actual coincide con la última copia conocida del servidor.
    pub subido: Option<bool>,
}

/// Algo que un proyecto puede volver a crear.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Artefacto {
    /// La capa.
    pub capa: Capa,
    /// Dónde está dentro del proyecto, solo para mostrar.
    pub lugar: String,
    /// Cómo se vuelve a crear y a qué coste.
    pub recuperar: Textos,
    /// Coste de recuperarlo.
    pub coste: Coste,
}

/// Un proyecto de programación.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Proyecto {
    /// Identificador en la lista.
    pub id: u32,
    /// Nombre de su carpeta.
    pub nombre: String,
    /// Ruta, solo para mostrar.
    pub ruta: String,
    /// Último cambio fuera de los artefactos, en milisegundos desde 1970.
    pub fecha: i64,
    /// Lo que ocupa sin los artefactos.
    pub propio: u64,
    /// Lo que se puede volver a crear, de mayor a menor.
    pub artefactos: Vec<Artefacto>,
    /// `None` si no es un repositorio.
    pub git: Option<EstadoGit>,
}

/// Un análisis anterior.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Foto {
    /// Número en el registro.
    pub id: u32,
    /// Cuándo se hizo, en milisegundos desde 1970.
    pub fecha: i64,
    /// Lo que ocupaba lo analizado.
    pub en_disco: u64,
}

/// Una carpeta o archivo que ha cambiado de tamaño.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Cambio {
    /// Ruta, solo para mostrar.
    pub ruta: String,
    /// Tamaño anterior; `None` si no estaba o era menor que el mínimo guardado.
    pub antes: Option<u64>,
    /// Tamaño actual; `None` si ya no está o es menor que el mínimo guardado.
    pub ahora: Option<u64>,
    /// Lo que explica este sitio, sin contar lo que ya explican otros.
    #[ts(type = "number")]
    pub diferencia: i64,
    /// La capa actual, si existe.
    pub capa: Option<Capa>,
}

/// Qué ha cambiado desde otro análisis.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Comparacion {
    /// El análisis anterior.
    pub antes: Foto,
    /// Lo que ocupa ahora.
    pub en_disco: u64,
    /// Los cambios, de mayor a menor.
    pub cambios: Vec<Cambio>,
    /// Los cambios menores que esto se suman en `resto`.
    pub minimo: u64,
    /// Lo que suman los cambios pequeños.
    #[ts(type = "number")]
    pub resto: i64,
}

/// Algo que no se vuelve a sugerir.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Ignorado {
    /// Número en el registro.
    pub id: u32,
    /// Ruta, solo para mostrar.
    pub ruta: String,
    /// Desde cuándo, en milisegundos desde 1970.
    pub fecha: i64,
}

/// Formato del informe.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
#[ts(export)]
#[allow(missing_docs)]
pub enum FormatoInforme {
    Html,
    Csv,
    Json,
}
