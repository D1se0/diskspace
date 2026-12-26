//! Acceso de solo lectura a cada sistema operativo. Única crate donde se
//! admite `unsafe`, siempre con comentario `SAFETY`.
//!
//! Solo se leen directorios y metadatos, así que un archivo en la nube nunca se
//! descarga. La única excepción es [`abrir_contenido`], que los rechaza.

pub mod equipo;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
pub mod pantalla;
mod procesos;
#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;

#[cfg(target_os = "linux")]
use linux as so;
#[cfg(target_os = "macos")]
use macos as so;
#[cfg(windows)]
use windows as so;

pub use procesos::{Archivos, Procesos, Quien, Uso, pedir_cierre};
use std::borrow::Cow;
use std::ffi::{OsStr, OsString};
use std::io;
use std::path::{Path, PathBuf};
#[cfg(windows)]
pub use windows::hueco_papelera;

/// Qué es una entrada de directorio.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tipo {
    /// Archivo normal.
    Archivo,
    /// Carpeta que se puede recorrer.
    Carpeta,
    /// Enlace simbólico o junction: se cuenta, no se sigue.
    Enlace,
    /// Socket, tubería o dispositivo.
    Otro,
}

/// Identidad de un archivo dentro del equipo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Identidad {
    /// Volumen.
    pub volumen: u64,
    /// Inode o FileId.
    pub archivo: u128,
}

/// Mientras vive, el sistema no frena este programa aunque no esté en primer plano.
/// Fuera de Windows no hace nada.
#[derive(Debug)]
#[must_use]
pub struct SinFreno(());

impl SinFreno {
    /// Pide velocidad normal.
    pub fn pedir() -> Self {
        #[cfg(windows)]
        so::sin_freno(true);
        Self(())
    }
}

impl Drop for SinFreno {
    fn drop(&mut self) {
        #[cfg(windows)]
        so::sin_freno(false);
    }
}

impl Identidad {
    /// El sistema no dice qué archivo es. Nunca basta para moverlo o borrarlo.
    pub const DESCONOCIDA: Self = Self {
        volumen: u64::MAX,
        archivo: 0,
    };
}

/// Metadatos de una entrada, leídos sin abrir su contenido.
#[derive(Debug, Clone)]
pub struct Entrada {
    /// Nombre original, sin convertir.
    pub nombre: OsString,
    /// Tipo.
    pub tipo: Tipo,
    /// Tamaño que declara.
    pub logico: u64,
    /// Espacio reservado en disco.
    pub en_disco: u64,
    /// Identidad para reconocer enlaces duros.
    pub id: Identidad,
    /// Número de nombres que tiene, o `None` si no se sabe (Windows, archivos
    /// menores de 1 MB).
    pub enlaces: Option<u64>,
    /// Modificación, en segundos desde 1970.
    pub modificado: i64,
    /// Nanosegundos que añadir a `modificado`.
    pub nanos: u32,
    /// Su contenido está en la nube, no aquí.
    pub en_nube: bool,
}

/// Datos de un volumen según el sistema.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Espacio {
    /// Capacidad.
    pub total: u64,
    /// Ocupado.
    pub usado: u64,
    /// Disponible para el usuario.
    pub disponible: u64,
}

/// Lo que hay que saber del volumen antes de recorrerlo.
#[derive(Debug, Clone, Default)]
pub struct Volumen {
    /// Sistema de archivos, en minúsculas.
    pub sistema: String,
    /// La ruta analizada es la raíz del volumen.
    pub es_raiz: bool,
    /// Rutas donde empieza otro volumen: no se entra en ellas.
    pub montajes: Vec<PathBuf>,
}

impl Volumen {
    /// Varios archivos pueden compartir bloques (clones o reflinks), así que
    /// lo recuperable es un máximo.
    #[must_use]
    pub fn comparte_bloques(&self) -> bool {
        matches!(
            self.sistema.as_str(),
            "btrfs" | "xfs" | "apfs" | "zfs" | "bcachefs" | "refs"
        )
    }

    /// Puede haber instantáneas que retengan lo borrado.
    #[must_use]
    pub fn admite_instantaneas(&self) -> bool {
        matches!(
            self.sistema.as_str(),
            "btrfs" | "apfs" | "zfs" | "bcachefs" | "ntfs" | "refs"
        )
    }
}

/// Lee una carpeta y entrega cada entrada. `recibir` devuelve `false` para parar.
///
/// Las entradas que fallan llegan como error, sin detener el resto.
///
/// # Errors
/// Si la carpeta no se puede abrir.
pub fn leer_carpeta(
    ruta: &Path,
    recibir: &mut dyn FnMut(io::Result<Entrada>) -> bool,
) -> io::Result<()> {
    so::leer_carpeta(ruta, recibir)
}

/// Metadatos de la propia ruta, sin seguirla si es un enlace.
///
/// # Errors
/// Si no existe o no hay permiso.
pub fn describir(ruta: &Path) -> io::Result<Entrada> {
    so::describir(ruta)
}

/// Capacidad y ocupación del volumen que contiene `ruta`.
///
/// # Errors
/// Los del sistema.
pub fn espacio(ruta: &Path) -> io::Result<Espacio> {
    so::espacio(ruta)
}

/// Sistema de archivos y montajes interiores de `ruta`, ya canónica.
///
/// # Errors
/// Los del sistema.
pub fn volumen(ruta: &Path) -> io::Result<Volumen> {
    so::volumen(ruta)
}

/// Cuántos nombres tiene un archivo. No lee su contenido.
///
/// # Errors
/// Los del sistema.
pub fn numero_enlaces(ruta: &Path) -> io::Result<u64> {
    so::numero_enlaces(ruta)
}

/// Abre un archivo normal solo para leerlo. No sigue enlaces, no espera a
/// tuberías y no abre lo que está en la nube, para no descargarlo.
///
/// # Errors
/// Los del sistema, o si no es un archivo normal que esté en este equipo.
pub fn abrir_contenido(ruta: &Path) -> io::Result<std::fs::File> {
    let e = describir(ruta)?;
    if e.tipo != Tipo::Archivo || e.en_nube {
        return Err(io::Error::other("no es un archivo local"));
    }
    let f = so::abrir_contenido(ruta)?;
    // Pudo cambiar entre las dos llamadas.
    if !f.metadata()?.is_file() {
        return Err(io::Error::other("no es un archivo local"));
    }
    Ok(f)
}

/// Reconstruye un nombre a partir de `OsStr::as_encoded_bytes`.
#[must_use]
pub fn nombre_desde_bytes(b: &[u8]) -> Cow<'_, OsStr> {
    so::nombre_desde_bytes(b)
}

/// Las carpetas con esta forma se tratan como un solo elemento.
#[must_use]
pub fn es_paquete(nombre: &OsStr) -> bool {
    cfg!(target_os = "macos")
        && Path::new(nombre).extension().is_some_and(|e| {
            ["app", "photoslibrary", "framework", "bundle"]
                .iter()
                .any(|x| e.eq_ignore_ascii_case(x))
        })
}
