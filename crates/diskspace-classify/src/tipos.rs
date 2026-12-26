//! Categoría según la extensión. Es la señal más débil: solo describe, nunca
//! mejora un veredicto.

use diskspace_core::{Categoria, Zona};

pub(crate) fn por_extension(nombre: &str) -> Option<Categoria> {
    use Categoria as C;
    let (_, e) = nombre.rsplit_once('.')?;
    if e.len() > 8 {
        return None;
    }
    Some(match e.to_ascii_lowercase().as_str() {
        "jpg" | "jpeg" | "png" | "heic" | "heif" | "gif" | "webp" | "tif" | "tiff" | "bmp"
        | "raw" | "cr2" | "cr3" | "nef" | "arw" | "dng" | "svg" | "psd" | "avif" => C::Fotos,
        "mp4" | "mkv" | "mov" | "avi" | "webm" | "m4v" | "wmv" | "mpg" | "mpeg" | "mts"
        | "m2ts" | "3gp" | "flv" => C::Video,
        "mp3" | "flac" | "wav" | "m4a" | "ogg" | "opus" | "aac" | "aiff" | "wma" => C::Audio,
        "zip" | "7z" | "rar" | "tar" | "gz" | "xz" | "bz2" | "zst" | "tgz" => C::Comprimidos,
        "pdf" | "doc" | "docx" | "odt" | "xls" | "xlsx" | "ods" | "ppt" | "pptx" | "odp"
        | "txt" | "md" | "epub" | "csv" | "rtf" => C::Documentos,
        "exe" | "msi" | "dmg" | "pkg" | "deb" | "rpm" | "appimage" | "iso" => C::Descargas,
        "db" | "sqlite" | "sqlite3" | "mdb" | "accdb" => C::BasesDatos,
        "gguf" | "safetensors" | "onnx" => C::ModelosIa,
        "qcow2" | "vdi" | "vmdk" | "vhdx" | "vhd" => C::MaquinasVirtuales,
        _ => return None,
    })
}

/// Testigo al que va una categoría si la regla no dice otra cosa.
pub(crate) fn zona(c: Categoria) -> Zona {
    use Categoria as C;
    match c {
        C::Sistema | C::ActualizacionesAntiguas => Zona::Sistema,
        C::Aplicaciones | C::DatosApps | C::Caches | C::Temporales | C::Registros => {
            Zona::Aplicaciones
        }
        C::Fotos | C::Video | C::Audio => Zona::FotosVideo,
        C::Descargas => Zona::Descargas,
        C::DependenciasDesarrollo
        | C::ArtefactosCompilacion
        | C::Contenedores
        | C::ModelosIa
        | C::MaquinasVirtuales => Zona::Desarrollo,
        C::Juegos => Zona::Juegos,
        C::Documentos
        | C::Comprimidos
        | C::CopiasSeguridad
        | C::BasesDatos
        | C::Correo
        | C::Nube
        | C::Duplicados
        | C::Desconocido
        | C::Papelera => Zona::Documentos,
    }
}
