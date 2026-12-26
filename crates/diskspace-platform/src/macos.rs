#![allow(unsafe_code)]
pub(crate) use crate::unix::{abrir_contenido, espacio, nombre_desde_bytes, numero_enlaces};
use crate::{Entrada, Volumen, unix};
use std::ffi::{CStr, OsStr};
use std::fs::Metadata;
use std::io;
use std::os::macos::fs::MetadataExt;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

/// `SF_DATALESS` de `sys/stat.h`: el contenido vive en la nube.
const SF_DATALESS: u32 = 0x4000_0000;

fn sin_datos(m: &Metadata) -> bool {
    m.st_flags() & SF_DATALESS != 0
}

pub(crate) fn leer_carpeta(
    ruta: &Path,
    recibir: &mut dyn FnMut(io::Result<Entrada>) -> bool,
) -> io::Result<()> {
    unix::leer_carpeta(ruta, recibir, sin_datos)
}

pub(crate) fn describir(ruta: &Path) -> io::Result<Entrada> {
    let m = ruta.symlink_metadata()?;
    Ok(unix::entrada(
        ruta.file_name().unwrap_or_default().to_owned(),
        &m,
        sin_datos(&m),
    ))
}

/// Al no entrar en `/System/Volumes/*`, el volumen de datos de APFS se cuenta
/// una sola vez, a través de sus enlaces fijos (`/Users`, `/Applications`…).
pub(crate) fn volumen(ruta: &Path) -> io::Result<Volumen> {
    // SAFETY: con puntero nulo y tamaño 0, `getfsstat` solo devuelve cuántos hay.
    let n = unsafe { libc::getfsstat(std::ptr::null_mut(), 0, libc::MNT_NOWAIT) };
    let cuantos = usize::try_from(n).map_err(|_| io::Error::last_os_error())? + 8;
    let mut lista: Vec<libc::statfs> = Vec::with_capacity(cuantos);
    let bytes = i32::try_from(cuantos * size_of::<libc::statfs>()).map_err(io::Error::other)?;
    // SAFETY: el búfer tiene capacidad para `bytes`, y `getfsstat` no escribe más.
    let n = unsafe { libc::getfsstat(lista.as_mut_ptr(), bytes, libc::MNT_NOWAIT) };
    let n = usize::try_from(n).map_err(|_| io::Error::last_os_error())?;
    // SAFETY: el sistema ha inicializado los `n` primeros elementos.
    unsafe { lista.set_len(n.min(cuantos)) };

    let mut v = Volumen::default();
    let mut mejor = 0;
    for s in &lista {
        // SAFETY: el sistema termina en nulo ambos campos, de tamaño fijo.
        let (punto, tipo) = unsafe {
            (
                CStr::from_ptr(s.f_mntonname.as_ptr()),
                CStr::from_ptr(s.f_fstypename.as_ptr()),
            )
        };
        let punto = PathBuf::from(OsStr::from_bytes(punto.to_bytes()));
        if punto != ruta && punto.starts_with(ruta) {
            v.montajes.push(punto);
        } else if ruta.starts_with(&punto) && punto.as_os_str().len() >= mejor {
            mejor = punto.as_os_str().len();
            v.sistema = tipo.to_string_lossy().to_lowercase();
            v.es_raiz = punto == ruta;
        }
    }
    Ok(v)
}
