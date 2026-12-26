use diskspace_core::MotivoLimpieza as M;
use std::io;

/// Por qué no se ha hecho algo. Siempre implica que el elemento sigue entero.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{motivo:?}{}", detalle.as_ref().map(|d| format!(": {d}")).unwrap_or_default())]
pub struct Fallo {
    /// Causa, para explicarla.
    pub motivo: M,
    /// Detalle técnico.
    pub detalle: Option<String>,
}

impl Fallo {
    pub(crate) fn con(motivo: M, detalle: impl ToString) -> Self {
        Self {
            motivo,
            detalle: Some(detalle.to_string()),
        }
    }
}

impl From<M> for Fallo {
    fn from(motivo: M) -> Self {
        Self {
            motivo,
            detalle: None,
        }
    }
}

impl From<io::Error> for Fallo {
    fn from(e: io::Error) -> Self {
        use io::ErrorKind as K;
        let motivo = match e.kind() {
            K::NotFound => M::Desaparecido,
            K::PermissionDenied | K::ReadOnlyFilesystem => M::SinPermiso,
            K::StorageFull | K::QuotaExceeded => M::DiscoLleno,
            K::AlreadyExists | K::DirectoryNotEmpty => M::DestinoOcupado,
            K::CrossesDevices => M::OtroVolumen,
            K::ResourceBusy | K::ExecutableFileBusy => M::EnUso,
            // Un enlace o un archivo donde antes había una carpeta.
            K::NotADirectory => M::Cambiado,
            _ => match e.raw_os_error() {
                // ERROR_SHARING_VIOLATION y ERROR_LOCK_VIOLATION.
                Some(32 | 33) if cfg!(windows) => M::EnUso,
                // ELOOP: hay un enlace en medio de la ruta.
                Some(40) if cfg!(target_os = "linux") => M::Cambiado,
                Some(62) if cfg!(target_os = "macos") => M::Cambiado,
                _ => M::Otro,
            },
        };
        Self::con(motivo, e)
    }
}

impl From<diskspace_store::Error> for Fallo {
    fn from(e: diskspace_store::Error) -> Self {
        let lleno = matches!(&e, diskspace_store::Error::Base(b) if b.to_string().contains("full"));
        Self::con(if lleno { M::DiscoLleno } else { M::Otro }, e)
    }
}

pub(crate) type R<T> = Result<T, Fallo>;

impl From<Fallo> for diskspace_core::Rechazo {
    fn from(f: Fallo) -> Self {
        Self {
            motivo: f.motivo,
            detalle: f.detalle,
        }
    }
}
