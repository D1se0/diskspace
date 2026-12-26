//! Lo que la interfaz sabe de una versión nueva.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Qué versión hay en marcha y si puede actualizarse sola.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Version {
    /// La que está en marcha.
    pub actual: String,
    /// Falso si se compiló sin dirección de actualizaciones o no viene de un
    /// paquete que sepa sustituirse.
    pub actualizable: bool,
}

/// Una versión más nueva que la instalada.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Novedad {
    /// Número de la versión nueva.
    pub version: String,
    /// Qué cambia, en texto sin formato. Viene de la red.
    pub notas: Option<String>,
}

/// Cuánto se ha descargado.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AvanceDescarga {
    /// Bytes recibidos.
    #[ts(type = "number")]
    pub bytes: u64,
    /// Bytes totales, si el servidor lo dice.
    #[ts(type = "number | null")]
    pub total: Option<u64>,
}

/// Por qué no se ha podido buscar o instalar. La versión instalada sigue igual.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
#[ts(export)]
pub enum MotivoActualizacion {
    /// No se pudo consultar o descargar.
    Red,
    /// Lo descargado no lleva la firma de quien publica Diskspace.
    Firma,
    /// Hay una limpieza o un análisis en marcha.
    Ocupado,
    /// Se descargó y se comprobó, pero no se pudo instalar.
    Instalar,
}

/// Una actualización que no ha salido adelante.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FalloActualizacion {
    /// Causa.
    pub motivo: MotivoActualizacion,
    /// Detalle técnico.
    pub detalle: Option<String>,
}
