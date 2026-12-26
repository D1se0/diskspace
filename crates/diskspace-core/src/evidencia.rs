use crate::Textos;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Resultado de una comprobación concreta.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
#[ts(export)]
pub enum EstadoEvidencia {
    /// Respalda que se pueda retirar.
    AFavor,
    /// Desaconseja o impide retirarlo.
    EnContra,
    /// No se ha podido comprobar; se muestra siempre.
    NoComprobable,
}

/// Qué se ha comprobado.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
#[ts(export)]
pub enum TipoEvidencia {
    /// Ruta del sistema o dato crítico: nunca se borra.
    Proteccion,
    /// Lo tiene abierto un proceso.
    Abierto,
    /// Pertenece a un paquete o aplicación instalada.
    Propietario,
    /// Lo referencia un servicio, una tarea u otro archivo.
    Referencia,
    /// Forma parte de un proyecto activo.
    ProyectoActivo,
    /// Existe un procedimiento para volver a generarlo.
    Regenerable,
    /// Está sincronizado con la nube.
    Nube,
    /// Es la única copia conocida.
    CopiaUnica,
    /// Antigüedad según la fecha indicada.
    Antiguedad,
}

/// Una comprobación con su resultado.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Evidencia {
    /// Qué se comprobó.
    pub tipo: TipoEvidencia,
    /// Qué resultado dio.
    pub estado: EstadoEvidencia,
    /// En qué se basa: dónde se miró o qué se encontró.
    pub detalle: Option<Textos>,
}

impl Evidencia {
    /// Una evidencia sin más explicación.
    #[must_use]
    pub fn nueva(tipo: TipoEvidencia, estado: EstadoEvidencia) -> Self {
        Self {
            tipo,
            estado,
            detalle: None,
        }
    }

    /// Añade en qué se basa.
    #[must_use]
    pub fn con(mut self, es: impl Into<String>, en: impl Into<String>) -> Self {
        self.detalle = Some(Textos {
            es: es.into(),
            en: en.into(),
        });
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_detalle_va_en_los_dos_idiomas() {
        let e = Evidencia::nueva(TipoEvidencia::Abierto, EstadoEvidencia::EnContra);
        assert!(e.detalle.is_none());
        let d = e.con("Lo usa «x».", "“x” is using it.").detalle.unwrap();
        assert_eq!(
            (d.es.as_str(), d.en.as_str()),
            ("Lo usa «x».", "“x” is using it.")
        );
    }
}
