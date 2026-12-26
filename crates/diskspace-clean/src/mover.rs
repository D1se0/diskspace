//! Mover sin pisar nada y sin equivocarse de archivo.
//!
//! Se comprueba la identidad antes y después. Si otro programa cambia el
//! archivo justo entre medias, lo movido vuelve a su sitio.

use crate::fallo::{Fallo, R};
use diskspace_core::MotivoLimpieza as M;
use diskspace_platform::Identidad;
use std::path::Path;

#[cfg(unix)]
pub(crate) use so::{Sitio, sincronizar};

/// Qué hay en una ruta, sin seguir un enlace final. `None` si no hay nada.
pub(crate) fn identidad(p: &Path) -> Option<Identidad> {
    diskspace_platform::describir(p).ok().map(|e| e.id)
}

#[cfg(test)]
thread_local! {
    /// Lo que hace «otro programa» entre la comprobación y el movimiento.
    pub(crate) static ENTRE: std::cell::RefCell<Option<Box<dyn FnOnce()>>> = const { std::cell::RefCell::new(None) };
    /// Lo que hace justo después de moverlo, antes de comprobarlo.
    pub(crate) static DESPUES: std::cell::RefCell<Option<Box<dyn FnOnce()>>> = const { std::cell::RefCell::new(None) };
}

/// Mueve `de` a `a`, que no debe existir, solo si es el archivo `id`.
pub(crate) fn mover(de: &Path, a: &Path, id: Identidad) -> R<()> {
    let (de, a) = (so::Sitio::abrir(de)?, so::Sitio::abrir(a)?);
    if de.identidad()? != id {
        return Err(M::Cambiado.into());
    }
    #[cfg(test)]
    ENTRE.with_borrow_mut(|f| f.take().map(|f| f()));
    de.mover_a(&a)?;
    #[cfg(test)]
    DESPUES.with_borrow_mut(|f| f.take().map(|f| f()));
    if a.identidad()? != id {
        // Lo han cambiado en el último instante: se deshace.
        return match a.mover_a(&de) {
            Ok(()) => Err(M::Cambiado.into()),
            Err(e) => Err(Fallo::con(
                M::Otro,
                format!(
                    "otro programa lo cambió durante el movimiento y no he podido devolverlo: {e}"
                ),
            )),
        };
    }
    #[cfg(unix)]
    {
        sincronizar(&de);
        sincronizar(&a);
    }
    Ok(())
}

#[cfg(unix)]
mod so {
    use super::*;
    use rustix::fs::{
        AtFlags, CWD, Mode, OFlags, RenameFlags, fsync, openat, renameat_with, statat,
    };
    use std::ffi::OsString;
    use std::os::fd::OwnedFd;
    use std::path::Component;

    #[cfg(target_os = "linux")]
    const SOLO_PASAR: OFlags = OFlags::PATH;
    #[cfg(not(target_os = "linux"))]
    const SOLO_PASAR: OFlags = OFlags::RDONLY;

    /// Un nombre dentro de una carpeta abierta: aunque alguien cambie la ruta
    /// que lleva a ella, se sigue actuando en la misma carpeta.
    pub(crate) struct Sitio {
        pub carpeta: OwnedFd,
        pub nombre: OsString,
    }

    impl Sitio {
        /// Abre la carpeta que contiene `p` paso a paso, sin aceptar enlaces.
        pub(crate) fn abrir(p: &Path) -> R<Self> {
            let (Some(madre), Some(nombre)) = (p.parent(), p.file_name()) else {
                return Err(M::Protegido.into());
            };
            Ok(Self {
                carpeta: carpeta(madre)?,
                nombre: nombre.to_owned(),
            })
        }

        pub(crate) fn identidad(&self) -> R<Identidad> {
            let s = statat(&self.carpeta, &self.nombre, AtFlags::SYMLINK_NOFOLLOW)
                .map_err(std::io::Error::from)?;
            Ok(id(&s))
        }

        pub(crate) fn mover_a(&self, a: &Self) -> std::io::Result<()> {
            Ok(renameat_with(
                &self.carpeta,
                &self.nombre,
                &a.carpeta,
                &a.nombre,
                RenameFlags::NOREPLACE,
            )?)
        }
    }

    #[allow(clippy::unnecessary_cast, clippy::cast_sign_loss)]
    pub(crate) fn id(s: &rustix::fs::Stat) -> Identidad {
        Identidad {
            volumen: s.st_dev as u64,
            archivo: u128::from(s.st_ino as u64),
        }
    }

    pub(crate) fn carpeta(p: &Path) -> R<OwnedFd> {
        let f = SOLO_PASAR | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
        let mut d = None;
        for c in p.components() {
            let n = match c {
                Component::RootDir => std::ffi::OsStr::new("/"),
                Component::Normal(n) if d.is_some() => n,
                _ => return Err(Fallo::con(M::Otro, "la ruta no es absoluta")),
            };
            let r = match &d {
                None => openat(CWD, n, f, Mode::empty()),
                Some(d) => openat(d, n, f, Mode::empty()),
            };
            d = Some(r.map_err(std::io::Error::from)?);
        }
        d.ok_or_else(|| Fallo::con(M::Otro, "ruta vacía"))
    }

    /// Lleva el cambio al disco. Si no se puede, el registro lo reconcilia.
    pub(crate) fn sincronizar(s: &Sitio) {
        let f = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC;
        if let Ok(d) = openat(&s.carpeta, ".", f, Mode::empty()) {
            let _ = fsync(d);
        }
    }
}

#[cfg(windows)]
mod so {
    use super::*;
    use std::path::PathBuf;

    pub(crate) struct Sitio(PathBuf);

    impl Sitio {
        pub(crate) fn abrir(p: &Path) -> R<Self> {
            let (Some(madre), Some(nombre)) = (p.parent(), p.file_name()) else {
                return Err(M::Protegido.into());
            };
            // Si la carpeta es ahora un enlace a otra, la ruta real cambia.
            if madre.canonicalize()? != madre {
                return Err(M::Cambiado.into());
            }
            Ok(Self(madre.join(nombre)))
        }

        pub(crate) fn identidad(&self) -> R<Identidad> {
            Ok(diskspace_platform::describir(&self.0)?.id)
        }

        /// `MoveFileW` falla si el destino existe.
        pub(crate) fn mover_a(&self, a: &Self) -> std::io::Result<()> {
            let texto = |p: &Path| {
                p.to_str()
                    .map(str::to_owned)
                    .ok_or_else(|| std::io::Error::other("el nombre no es Unicode válido"))
            };
            winsafe::MoveFile(&texto(&self.0)?, &texto(&a.0)?)
                .map_err(|e| std::io::Error::from_raw_os_error(e.raw() as i32))
        }
    }
}
#[cfg(unix)]
pub(crate) use so::id;
