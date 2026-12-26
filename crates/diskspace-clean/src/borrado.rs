//! Borrado definitivo. Solo elimina lo que figura en el inventario: lo que
//! haya aparecido o cambiado después se queda.

use crate::fallo::{Fallo, R};
use crate::inventario::{Clave, Inventario};
use diskspace_core::MotivoLimpieza as M;
use diskspace_platform::{Tipo, describir};
use std::path::Path;

/// Borra `ruta` según su inventario. Devuelve cuántas cosas ha dejado.
pub(crate) fn borrar(ruta: &Path, inv: &Inventario, paso: &mut dyn FnMut()) -> R<u64> {
    let e = describir(ruta)?;
    if e.id != inv.id || !inv.vistos.contains(&Clave::de(&e)) {
        return Err(M::Cambiado.into());
    }
    if matches!(e.tipo, Tipo::Enlace | Tipo::Otro) {
        return Err(Fallo::from(M::Enlace));
    }
    so::borrar(ruta, e.tipo == Tipo::Carpeta, inv, paso)
}

#[cfg(unix)]
mod so {
    use super::*;
    use crate::mover::{Sitio, id};
    use rustix::fs::{
        AtFlags, Dir, FileType, Mode, OFlags, fchmod, fstat, openat, statat, unlinkat,
    };
    use rustix::io::Errno;
    use std::ffi::OsStr;
    use std::os::fd::{AsFd, BorrowedFd};
    use std::os::unix::ffi::OsStrExt;

    /// Cada nivel mantiene una carpeta abierta y el sistema permite unas 1000.
    const PROFUNDIDAD: u32 = 400;

    pub(super) fn borrar(
        ruta: &Path,
        carpeta: bool,
        inv: &Inventario,
        paso: &mut dyn FnMut(),
    ) -> R<u64> {
        let s = Sitio::abrir(ruta)?;
        if s.identidad()? != inv.id {
            return Err(M::Cambiado.into());
        }
        let mut quedan = 0;
        quitar(
            s.carpeta.as_fd(),
            &s.nombre,
            carpeta,
            inv,
            &mut quedan,
            0,
            paso,
        )
        .map_err(std::io::Error::from)?;
        Ok(quedan)
    }

    fn quitar(
        madre: BorrowedFd<'_>,
        nombre: &OsStr,
        carpeta: bool,
        inv: &Inventario,
        quedan: &mut u64,
        nivel: u32,
        paso: &mut dyn FnMut(),
    ) -> Result<(), Errno> {
        if carpeta {
            if nivel > PROFUNDIDAD {
                *quedan += 1;
                return Ok(());
            }
            let f = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
            let d = openat(madre, nombre, f, Mode::empty())?;
            // Lo abierto debe ser una carpeta revisada, no una puesta en su lugar.
            let s = fstat(&d)?;
            if !inv.vistos.contains(&clave(&s)) {
                *quedan += 1;
                return Ok(());
            }
            let antes = *quedan;
            let nombres: Vec<_> = Dir::read_from(&d)?
                .filter_map(Result::ok)
                .map(|e| e.file_name().to_owned())
                .filter(|n| !matches!(n.to_bytes(), b"." | b".."))
                .collect();
            // Algunas cachés dejan sus carpetas en solo lectura.
            let propio = Mode::from_raw_mode(s.st_mode);
            if !nombres.is_empty() && !propio.contains(Mode::WUSR | Mode::XUSR) {
                let _ = fchmod(&d, propio | Mode::RWXU);
            }
            for n in nombres {
                let n = OsStr::from_bytes(n.to_bytes());
                let s = match statat(&d, n, AtFlags::SYMLINK_NOFOLLOW) {
                    Ok(s) => s,
                    Err(Errno::NOENT) => continue,
                    Err(e) => return Err(e),
                };
                if inv.vistos.contains(&clave(&s)) {
                    let c = FileType::from_raw_mode(s.st_mode) == FileType::Directory;
                    quitar(d.as_fd(), n, c, inv, quedan, nivel + 1, paso)?;
                } else {
                    *quedan += 1;
                }
            }
            if *quedan > antes {
                return Ok(());
            }
        }
        let f = if carpeta {
            AtFlags::REMOVEDIR
        } else {
            AtFlags::empty()
        };
        match unlinkat(madre, nombre, f) {
            Ok(()) | Err(Errno::NOENT) => {}
            // Ha aparecido algo mientras se vaciaba.
            Err(Errno::NOTEMPTY) => *quedan += 1,
            Err(e) => return Err(e),
        }
        paso();
        Ok(())
    }

    #[allow(clippy::unnecessary_cast, clippy::cast_sign_loss)]
    fn clave(s: &rustix::fs::Stat) -> Clave {
        Clave::nueva(
            id(s),
            match FileType::from_raw_mode(s.st_mode) {
                FileType::RegularFile => Tipo::Archivo,
                FileType::Directory => Tipo::Carpeta,
                FileType::Symlink => Tipo::Enlace,
                _ => Tipo::Otro,
            },
            s.st_size as u64,
            s.st_mtime as i64,
            s.st_mtime_nsec as u32,
        )
    }
}

#[cfg(windows)]
mod so {
    use super::*;
    use diskspace_platform::leer_carpeta;
    use std::fs;

    pub(super) fn borrar(
        ruta: &Path,
        carpeta: bool,
        inv: &Inventario,
        paso: &mut dyn FnMut(),
    ) -> R<u64> {
        if ruta
            .parent()
            .map(Path::canonicalize)
            .transpose()?
            .as_deref()
            != ruta.parent()
        {
            return Err(M::Cambiado.into());
        }
        let mut quedan = 0;
        quitar(ruta, carpeta, inv, &mut quedan, paso)?;
        Ok(quedan)
    }

    fn quitar(
        ruta: &Path,
        carpeta: bool,
        inv: &Inventario,
        quedan: &mut u64,
        paso: &mut dyn FnMut(),
    ) -> std::io::Result<()> {
        // Se vuelve a mirar en el último momento.
        let e = describir(ruta)?;
        if !inv.vistos.contains(&Clave::de(&e)) {
            *quedan += 1;
            return Ok(());
        }
        if carpeta {
            let antes = *quedan;
            let mut l = Vec::new();
            leer_carpeta(ruta, &mut |e| {
                l.push(e);
                true
            })?;
            for e in l {
                let e = e?;
                quitar(
                    &ruta.join(&e.nombre),
                    e.tipo == Tipo::Carpeta,
                    inv,
                    quedan,
                    paso,
                )?;
            }
            if *quedan > antes {
                return Ok(());
            }
            fs::remove_dir(ruta)?;
        } else if e.tipo == Tipo::Enlace {
            // Un enlace a carpeta se quita como carpeta; su destino no se toca.
            fs::remove_file(ruta).or_else(|_| fs::remove_dir(ruta))?;
        } else {
            fs::remove_file(ruta)?;
        }
        paso();
        Ok(())
    }
}
