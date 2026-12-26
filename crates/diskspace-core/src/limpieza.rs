use crate::{Categoria, Evidencia, Textos, Veredicto};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Qué se hace con lo elegido.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
#[ts(export)]
pub enum ModoLimpieza {
    /// A la papelera del sistema. Se puede deshacer.
    Papelera,
    /// Para siempre.
    Definitivo,
}

/// Por qué algo no se ha retirado, restaurado o borrado.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
#[ts(export)]
pub enum MotivoLimpieza {
    /// Está en la lista de protección, o contiene algo que lo está.
    Protegido,
    /// Un programa lo tiene abierto o depende de ello.
    EnUso,
    /// No es lo mismo que se revisó.
    Cambiado,
    /// Ya no está.
    Desaparecido,
    /// Es un enlace a otro sitio.
    Enlace,
    /// Parte de su contenido está en otro disco.
    OtroVolumen,
    /// Este disco no tiene papelera, o no cabe en ella.
    SinPapelera,
    /// El sistema no lo permite.
    SinPermiso,
    /// Se limpia con el programa que lo creó.
    Herramienta,
    /// Ya está en la papelera.
    YaEnPapelera,
    /// No se ha podido leer entero.
    Ilegible,
    /// No queda espacio ni para anotarlo.
    DiscoLleno,
    /// Hay otra cosa en su sitio original.
    DestinoOcupado,
    /// La persona detuvo la operación antes de llegar a él.
    Cancelado,
    /// La app se cerró antes de terminar.
    Interrumpido,
    /// No está en su sitio ni en la papelera.
    SinRastro,
    /// Su disco no está conectado.
    SinDisco,
    /// Se eligió por ser una copia y no se ha podido comprobar que quede otra.
    SinCopia,
    /// Contenido personal: el borrado definitivo es de uno en uno.
    PersonalEnGrupo,
    /// Otro fallo del sistema.
    Otro,
}

/// Un elemento de un plan. Lo que lleva `motivo` no se puede retirar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ElementoPlan {
    /// Identificador que envía la interfaz.
    pub id: u32,
    /// Nombre visible.
    pub nombre: Textos,
    /// Ruta, solo para mostrar.
    pub ruta: String,
    /// Tipo de contenido.
    pub categoria: Categoria,
    /// Veredicto recién comprobado.
    pub veredicto: Veredicto,
    /// Espacio que ocupa.
    pub en_disco: u64,
    /// Espacio que se liberaría.
    pub recuperable: u64,
    /// `recuperable` es un máximo.
    pub recuperable_es_maximo: bool,
    /// Archivos que contiene.
    pub archivos: u32,
    /// Está sincronizado: puede desaparecer también en otros dispositivos.
    pub nube: bool,
    /// Qué pasa si se retira.
    pub si_se_borra: Textos,
    /// Cómo se recupera después de borrarlo.
    pub recuperar: Textos,
    /// Orden oficial que lo limpia, solo para mostrar.
    pub herramienta: Option<String>,
    /// Lo comprobado al preparar el plan.
    pub evidencias: Vec<Evidencia>,
    /// Por qué se queda donde está.
    pub motivo: Option<MotivoLimpieza>,
    /// Detalle técnico del motivo.
    pub detalle: Option<String>,
}

/// Lista cerrada de lo que se va a hacer. No cambia después de crearse:
/// si algo se mueve en el disco, ese elemento se omite.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Plan {
    /// Identificador que envía la interfaz.
    pub id: u32,
    /// Cuándo se preparó, en milisegundos desde 1970.
    pub creado: i64,
    /// Primero lo que más conviene mirar.
    pub elementos: Vec<ElementoPlan>,
    /// Puede haber instantáneas que retengan el espacio.
    pub instantaneas: bool,
}

/// En qué punto está un elemento. Se anota antes de cada acción.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
#[ts(export)]
pub enum EstadoElemento {
    /// Sin tocar.
    Pendiente,
    /// De camino a la papelera.
    Moviendo,
    /// En la papelera.
    EnPapelera,
    /// De vuelta a su sitio.
    Restaurando,
    /// En su sitio otra vez.
    Restaurado,
    /// Borrándose para siempre.
    Borrando,
    /// Ya no existe.
    Borrado,
    /// Solo se ha borrado una parte.
    AMedias,
    /// No se ha tocado; el motivo dice por qué.
    Omitido,
    /// No está donde debería.
    Perdido,
}

/// Un elemento del historial.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ElementoHistorial {
    /// Identificador que envía la interfaz.
    pub id: u32,
    /// Nombre visible.
    pub nombre: Textos,
    /// Ruta original, solo para mostrar.
    pub ruta: String,
    /// Tipo de contenido.
    pub categoria: Categoria,
    /// Veredicto de aquel momento.
    pub veredicto: Veredicto,
    /// Evidencias de aquel momento.
    pub evidencias: Vec<Evidencia>,
    /// Espacio que ocupaba.
    pub en_disco: u64,
    /// Espacio que libera al borrarse.
    pub recuperable: u64,
    /// Archivos que contenía.
    pub archivos: u32,
    /// Cómo está ahora.
    pub estado: EstadoElemento,
    /// Por qué no se hizo, si no se hizo.
    pub motivo: Option<MotivoLimpieza>,
    /// Detalle técnico del motivo.
    pub detalle: Option<String>,
    /// Sigue en la papelera y se puede devolver a su sitio.
    pub restaurable: bool,
}

/// Una operación del historial.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Operacion {
    /// Identificador.
    pub id: u32,
    /// Cuándo empezó, en milisegundos desde 1970.
    pub fecha: i64,
    /// Qué se pidió.
    pub modo: ModoLimpieza,
    /// Se detuvo a petición.
    pub cancelada: bool,
    /// La app se cerró a mitad.
    pub interrumpida: bool,
    /// Lo que ocupa lo que ahora está en la papelera por esta operación.
    pub en_papelera: u64,
    /// Lo que ya se ha borrado para siempre.
    pub borrado: u64,
    /// Espacio libre que ganó el disco, medido antes y después.
    pub medido: Option<i64>,
    /// Elementos, en el orden del plan.
    pub elementos: Vec<ElementoHistorial>,
}

/// Mensaje durante una operación.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AvanceOperacion {
    /// Elementos ya tratados.
    pub hechos: u32,
    /// Elementos elegidos.
    pub total: u32,
    /// El que se está tratando.
    pub nombre: Textos,
}

/// Una petición que no se ha podido atender. Nada ha cambiado en el disco,
/// salvo lo que ya diga el historial.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Rechazo {
    /// Causa.
    pub motivo: MotivoLimpieza,
    /// Detalle técnico.
    pub detalle: Option<String>,
}

/// Lo que hay que contar del registro al abrir la app.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct EstadoRegistro {
    /// Operaciones que quedaron a mitad y ya se han comprobado en el disco.
    pub reconciliadas: Vec<Operacion>,
    /// El historial estaba dañado: se ha apartado aquí y se ha empezado otro.
    pub danado: Option<String>,
    /// Sin registro no se retira nada. Este es el motivo.
    pub fallo: Option<String>,
}
