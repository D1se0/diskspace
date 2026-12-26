use crate::{Entrada, Espacio, Identidad, Tipo};
use std::borrow::Cow;
use std::ffi::{OsStr, OsString};
use std::fs::Metadata;
use std::io;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::path::Path;

pub(crate) fn entrada(nombre: OsString, m: &Metadata, en_nube: bool) -> Entrada {
    let t = m.file_type();
    Entrada {
        nombre,
        tipo: if t.is_symlink() {
            Tipo::Enlace
        } else if t.is_dir() {
            Tipo::Carpeta
        } else if t.is_file() {
            Tipo::Archivo
        } else {
            Tipo::Otro
        },
        logico: m.size(),
        // POSIX cuenta los bloques en unidades de 512 bytes, sea cual sea el disco.
        en_disco: m.blocks() * 512,
        id: Identidad {
            volumen: m.dev(),
            archivo: m.ino().into(),
        },
        enlaces: Some(m.nlink()),
        modificado: m.mtime(),
        nanos: u32::try_from(m.mtime_nsec()).unwrap_or(0),
        en_nube,
    }
}

pub(crate) fn leer_carpeta(
    ruta: &Path,
    recibir: &mut dyn FnMut(io::Result<Entrada>) -> bool,
    en_nube: fn(&Metadata) -> bool,
) -> io::Result<()> {
    for e in std::fs::read_dir(ruta)? {
        // `DirEntry::metadata` no sigue enlaces simbólicos.
        let r = e.and_then(|e| {
            e.metadata()
                .map(|m| entrada(e.file_name(), &m, en_nube(&m)))
        });
        if !recibir(r) {
            break;
        }
    }
    Ok(())
}

pub(crate) fn espacio(ruta: &Path) -> io::Result<Espacio> {
    let s = rustix::fs::statvfs(ruta)?;
    Ok(Espacio {
        total: s.f_blocks * s.f_frsize,
        usado: s.f_blocks.saturating_sub(s.f_bfree) * s.f_frsize,
        disponible: s.f_bavail * s.f_frsize,
    })
}

pub(crate) fn abrir_contenido(ruta: &Path) -> io::Result<std::fs::File> {
    use rustix::fs::{Mode, OFlags};
    let f = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC;
    Ok(rustix::fs::open(ruta, f, Mode::empty())?.into())
}

pub(crate) fn numero_enlaces(ruta: &Path) -> io::Result<u64> {
    Ok(ruta.symlink_metadata()?.nlink())
}

pub(crate) fn nombre_desde_bytes(b: &[u8]) -> Cow<'_, OsStr> {
    Cow::Borrowed(OsStr::from_bytes(b))
}
