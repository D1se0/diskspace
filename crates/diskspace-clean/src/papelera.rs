//! La papelera de cada sistema.

use crate::fallo::{Fallo, R};
use crate::mover::identidad;
use crate::taller::Paso;
use diskspace_classify::Contexto;
use diskspace_core::MotivoLimpieza as M;
use diskspace_platform::Identidad;
use std::path::{Path, PathBuf};

/// Lo que se quiere retirar, con su identidad revisada.
#[derive(Debug, Clone, Copy)]
pub struct Objetivo<'a> {
    /// Ruta real.
    pub ruta: &'a Path,
    /// Qué debe haber ahí.
    pub id: Identidad,
}

/// Dónde ha quedado algo dentro de la papelera.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Lugar {
    /// El propio archivo o carpeta. `None` si aún no se sabe.
    pub archivo: Option<PathBuf>,
    /// El archivo que lo describe, si el sistema usa uno.
    pub info: Option<PathBuf>,
}

/// Lo que Diskspace necesita de una papelera.
pub trait Papelera: Send + Sync {
    /// Hay papelera para esta ruta, hasta donde se puede saber sin probar.
    fn disponible(&self, ruta: &Path) -> bool;

    /// Bytes que aún caben en la papelera de ese disco, si tiene un tope.
    fn hueco(&self, _ruta: &Path) -> Option<u64> {
        None
    }

    /// Mueve algo a la papelera. Llama a `registrar` antes de tocar nada.
    ///
    /// # Errors
    /// Si no se puede; entonces el objetivo sigue en su sitio.
    fn enviar(
        &self,
        o: Objetivo<'_>,
        registrar: &mut dyn FnMut(&Lugar) -> R<()>,
        paso: &dyn Fn(Paso),
    ) -> R<Lugar>;

    /// Busca por identidad algo que se envió desde `original`.
    fn buscar(&self, o: Objetivo<'_>) -> Option<Lugar>;

    /// `info` describe un elemento que estaba en `original`.
    fn describe(&self, info: &Path, original: &Path) -> bool;
}

/// ¿Está ya dentro de una papelera?
pub(crate) fn dentro(ruta: &Path) -> bool {
    ruta.components().any(|c| {
        let n = c.as_os_str().to_string_lossy();
        n.eq_ignore_ascii_case("$recycle.bin")
            || (cfg!(unix) && (n == ".Trash" || n == ".Trashes" || n.starts_with(".Trash-")))
    }) || (cfg!(target_os = "linux") && linux_dentro(ruta))
}

fn linux_dentro(ruta: &Path) -> bool {
    let v: Vec<_> = ruta.components().map(|c| c.as_os_str()).collect();
    v.windows(2).any(|p| p[0] == "share" && p[1] == "Trash")
}

/// La papelera de este sistema para este usuario.
#[must_use]
pub fn papelera_del_sistema(c: &Contexto) -> Box<dyn Papelera> {
    Box::new(so::Sistema::nueva(c))
}

/// Una papelera en otra carpeta, para probar sin tocar la del usuario.
#[cfg(target_os = "linux")]
#[must_use]
pub fn papelera_en(carpeta: &Path) -> Box<dyn Papelera> {
    Box::new(so::Sistema::en(Some(carpeta.into())))
}

#[cfg(target_os = "linux")]
mod so {
    //! Especificación de freedesktop.org, versión 1.0:
    //! <https://specifications.freedesktop.org/trash-spec/latest/>
    use super::*;
    use crate::mover::mover;
    use std::fs;
    use std::io::Write;
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt};

    pub(crate) struct Sistema {
        /// `$XDG_DATA_HOME/Trash`.
        casa: Option<PathBuf>,
        usuario: u32,
    }

    impl Sistema {
        pub(crate) fn nueva(_: &Contexto) -> Self {
            let datos = std::env::var_os("XDG_DATA_HOME")
                .map(PathBuf::from)
                .filter(|p| p.is_absolute())
                .or_else(|| diskspace_platform::equipo::personal().map(|p| p.join(".local/share")));
            Self::en(datos.map(|d| d.join("Trash")))
        }

        /// Con otra carpeta principal, para pruebas.
        pub(crate) fn en(casa: Option<PathBuf>) -> Self {
            Self {
                casa,
                usuario: rustix::process::getuid().as_raw(),
            }
        }

        /// Papeleras posibles para un archivo, por orden: carpeta y desde
        /// dónde se cuentan las rutas (`None`, absolutas).
        fn candidatas(&self, ruta: &Path) -> Vec<(PathBuf, Option<PathBuf>)> {
            let mut v = Vec::new();
            let Some(vol) = ruta.parent().and_then(volumen) else {
                return v;
            };
            if let Some(c) = &self.casa
                && c.ancestors().find(|p| p.exists()).and_then(volumen) == Some(vol)
            {
                v.push((c.clone(), None));
            }
            // La raíz del volumen: la última carpeta con el mismo dispositivo.
            let cima = ruta
                .ancestors()
                .skip(1)
                .take_while(|p| volumen(p) == Some(vol))
                .last();
            let Some(cima) = cima else { return v };
            // La común solo vale si es una carpeta de verdad con el bit de permanencia.
            let comun = cima.join(".Trash");
            if fs::symlink_metadata(&comun).is_ok_and(|m| m.is_dir() && m.mode() & 0o1000 != 0) {
                v.push((comun.join(self.usuario.to_string()), Some(cima.to_owned())));
            }
            v.push((
                cima.join(format!(".Trash-{}", self.usuario)),
                Some(cima.to_owned()),
            ));
            v
        }

        fn intentar(
            &self,
            o: Objetivo<'_>,
            papelera: &Path,
            desde: Option<&Path>,
            registrar: &mut dyn FnMut(&Lugar) -> R<()>,
            paso: &dyn Fn(Paso),
        ) -> R<Lugar> {
            for d in ["info", "files"] {
                fs::DirBuilder::new()
                    .recursive(true)
                    .mode(0o700)
                    .create(papelera.join(d))?;
            }
            // La papelera debe ser nuestra: en un disco compartido, otro podría prepararla.
            let papelera = papelera.canonicalize()?;
            if papelera.symlink_metadata()?.uid() != self.usuario {
                return Err(Fallo::con(M::SinPapelera, "la papelera es de otra persona"));
            }
            let nombre = o.ruta.file_name().unwrap_or_default().as_bytes();
            for n in 1..10_000u32 {
                let propio = nombre_en_papelera(nombre, n);
                let propio = std::ffi::OsStr::from_bytes(&propio);
                let archivo = papelera.join("files").join(propio);
                let mut info = papelera.join("info").join(propio).into_os_string();
                info.push(".trashinfo");
                let info = PathBuf::from(info);
                if archivo.symlink_metadata().is_ok() || info.symlink_metadata().is_ok() {
                    continue;
                }
                let lugar = Lugar {
                    archivo: Some(archivo.clone()),
                    info: Some(info.clone()),
                };
                registrar(&lugar)?;
                paso(Paso::Registrado);
                // Crear la ficha con exclusividad reserva el nombre.
                let mut f = match fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .mode(0o600)
                    .open(&info)
                {
                    Ok(f) => f,
                    Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                    Err(e) => return Err(e.into()),
                };
                paso(Paso::FichaCreada);
                let r = f
                    .write_all(&ficha(o.ruta, desde))
                    .and_then(|()| f.sync_all())
                    .map_err(Fallo::from)
                    .and_then(|()| {
                        paso(Paso::FichaEscrita);
                        mover(o.ruta, &archivo, o.id)
                    });
                if let Err(e) = r {
                    // La ficha es nuestra y no describe nada, salvo que algo haya quedado allí.
                    if archivo.symlink_metadata().is_err() {
                        let _ = fs::remove_file(&info);
                    }
                    if e.motivo == M::DestinoOcupado {
                        continue;
                    }
                    return Err(e);
                }
                paso(Paso::Movido);
                return Ok(lugar);
            }
            Err(Fallo::con(
                M::Otro,
                "no encuentro un nombre libre en la papelera",
            ))
        }
    }

    impl Papelera for Sistema {
        fn disponible(&self, ruta: &Path) -> bool {
            self.candidatas(ruta).iter().any(|(p, _)| {
                p.ancestors()
                    .find(|a| a.exists())
                    .is_some_and(|a| rustix::fs::access(a, rustix::fs::Access::WRITE_OK).is_ok())
            })
        }

        fn enviar(
            &self,
            o: Objetivo<'_>,
            registrar: &mut dyn FnMut(&Lugar) -> R<()>,
            paso: &dyn Fn(Paso),
        ) -> R<Lugar> {
            let mut ultimo = Fallo::from(M::SinPapelera);
            for (p, desde) in self.candidatas(o.ruta) {
                match self.intentar(o, &p, desde.as_deref(), registrar, paso) {
                    // Otro montaje del mismo disco, o una raíz donde no se puede escribir:
                    // se prueba la siguiente papelera.
                    Err(e) if e.motivo == M::OtroVolumen => {
                        ultimo = Fallo {
                            motivo: M::SinPapelera,
                            ..e
                        };
                    }
                    Err(e) if e.motivo == M::SinPermiso && desde.is_some() && !p.exists() => {
                        ultimo = Fallo {
                            motivo: M::SinPapelera,
                            ..e
                        };
                    }
                    otro => return otro,
                }
            }
            Err(ultimo)
        }

        fn buscar(&self, o: Objetivo<'_>) -> Option<Lugar> {
            self.candidatas(o.ruta).into_iter().find_map(|(p, _)| {
                let archivo = por_identidad(&p.join("files"), o.id)?;
                let mut info = p.join("info").join(archivo.file_name()?).into_os_string();
                info.push(".trashinfo");
                Some(Lugar {
                    archivo: Some(archivo),
                    info: Some(info.into()),
                })
            })
        }

        fn describe(&self, info: &Path, original: &Path) -> bool {
            let Ok(t) = fs::read(info) else { return false };
            // Un cierre entre crearla y escribirla la deja vacía.
            if t.is_empty() {
                return true;
            }
            let es = |desde: Option<&Path>| {
                let l = linea_ruta(original, desde);
                t.split(|b| *b == b'\n').any(|x| x == l)
            };
            es(None) || original.ancestors().any(|a| es(Some(a)))
        }
    }

    fn volumen(p: &Path) -> Option<u64> {
        p.symlink_metadata().ok().map(|m| m.dev())
    }

    /// El mismo nombre, con un número si está cogido y sin pasar de 255 bytes.
    fn nombre_en_papelera(n: &[u8], i: u32) -> Vec<u8> {
        let cola = if i == 1 {
            String::new()
        } else {
            format!(".{i}")
        };
        // `.trashinfo` también tiene que caber.
        let mut cabe = n.len().min(255 - 10 - cola.len());
        // No se corta un carácter UTF-8 por la mitad.
        while cabe < n.len() && cabe > 0 && n[cabe] & 0xC0 == 0x80 {
            cabe -= 1;
        }
        [&n[..cabe], cola.as_bytes()].concat()
    }

    fn linea_ruta(ruta: &Path, desde: Option<&Path>) -> Vec<u8> {
        let r = desde
            .and_then(|d| ruta.strip_prefix(d).ok())
            .unwrap_or(ruta);
        let mut s = b"Path=".to_vec();
        for b in r.as_os_str().as_bytes() {
            if b.is_ascii_alphanumeric() || b"-_.~/".contains(b) {
                s.push(*b);
            } else {
                s.extend(format!("%{b:02X}").bytes());
            }
        }
        s
    }

    fn ficha(ruta: &Path, desde: Option<&Path>) -> Vec<u8> {
        let ahora = jiff::ZonedDateTime::now()
            .strftime("%Y-%m-%dT%H:%M:%S")
            .to_string();
        [
            b"[Trash Info]\n",
            linea_ruta(ruta, desde).as_slice(),
            b"\nDeletionDate=",
            ahora.as_bytes(),
            b"\n",
        ]
        .concat()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn nombres_y_fichas() {
            assert_eq!(nombre_en_papelera(b"a.txt", 1), b"a.txt");
            assert_eq!(nombre_en_papelera(b"a.txt", 3), b"a.txt.3");
            let largo = "ñ".repeat(127);
            for i in [1, 2, 9999] {
                let n = nombre_en_papelera(largo.as_bytes(), i);
                assert!(n.len() <= 245 && std::str::from_utf8(&n).is_ok());
            }
            assert_eq!(
                linea_ruta(Path::new("/m/a b/ñ%\n"), Some(Path::new("/m"))),
                b"Path=a%20b/%C3%B1%25%0A"
            );
        }
    }
}

/// Busca en una carpeta el archivo con esta identidad.
fn por_identidad(carpeta: &Path, id: Identidad) -> Option<PathBuf> {
    let mut hallado = None;
    diskspace_platform::leer_carpeta(carpeta, &mut |e| {
        if let Ok(e) = e
            && e.id == id
        {
            hallado = Some(carpeta.join(e.nombre));
        }
        hallado.is_none()
    })
    .ok()?;
    hallado.filter(|p| identidad(p) == Some(id))
}

#[cfg(windows)]
mod so {
    //! Se usa `ITransferSource::RecycleItem` a través de la crate `trash`: a
    //! diferencia de `IFileOperation::DeleteItem`, nunca borra para siempre
    //! lo que no cabe en la papelera.
    use super::*;
    use crate::mover::mover;
    use std::path::Component;

    pub(crate) struct Sistema;

    impl Sistema {
        pub(crate) fn nueva(_: &Contexto) -> Self {
            Self
        }
    }

    impl Papelera for Sistema {
        fn disponible(&self, ruta: &Path) -> bool {
            use std::path::Prefix as P;
            matches!(
                ruta.components().next(),
                Some(Component::Prefix(p)) if matches!(p.kind(), P::Disk(_) | P::VerbatimDisk(_))
            ) && !cambia_al_mover(ruta)
        }

        fn hueco(&self, ruta: &Path) -> Option<u64> {
            diskspace_platform::hueco_papelera(ruta)
        }

        fn enviar(
            &self,
            o: Objetivo<'_>,
            registrar: &mut dyn FnMut(&Lugar) -> R<()>,
            paso: &dyn Fn(Paso),
        ) -> R<Lugar> {
            registrar(&Lugar::default())?;
            paso(Paso::Registrado);
            // Con varios envíos a la vez, Windows puede elegir un nombre ya usado en la
            // papelera. No mueve nada: basta con repetir.
            for quedan in (0..3).rev() {
                if diskspace_platform::describir(o.ruta)?.id != o.id {
                    return Err(M::Cambiado.into());
                }
                match trash::delete(o.ruta) {
                    Ok(()) => break,
                    Err(e) if quedan > 0 && repetido(&e) => {}
                    Err(e) => return Err(fallo(e)),
                }
            }
            paso(Paso::Movido);
            if let Some(l) = self.buscar(o) {
                return Ok(l);
            }
            if identidad(o.ruta) == Some(o.id) {
                return Err(Fallo::con(M::Otro, "Windows no lo ha movido"));
            }
            // Lo cambiaron en el último instante: lo que haya ido a la papelera vuelve.
            let mismo = |t: &trash::TrashItem| {
                o.ruta.ends_with(
                    t.original_path()
                        .strip_prefix(r"\\?\")
                        .unwrap_or(&t.original_path()),
                ) || o.ruta.to_string_lossy().trim_start_matches(r"\\?\")
                    == t.original_path().to_string_lossy()
            };
            let otro = trash::os_limited::list()
                .map_err(fallo)?
                .into_iter()
                .filter(mismo)
                .max_by_key(|t| t.time_deleted);
            if let Some(t) = otro {
                let p = PathBuf::from(&t.id);
                let p = p
                    .parent()
                    .and_then(|m| m.canonicalize().ok())
                    .map_or(p.clone(), |m| m.join(p.file_name().unwrap_or_default()));
                if let Some(id) = identidad(&p) {
                    mover(&p, o.ruta, id)?;
                    let _ = info(&p).map(std::fs::remove_file);
                    return Err(M::Cambiado.into());
                }
            }
            Err(Fallo::con(M::SinRastro, "no lo encuentro en la papelera"))
        }

        fn buscar(&self, o: Objetivo<'_>) -> Option<Lugar> {
            let raiz: PathBuf = o
                .ruta
                .components()
                .take_while(|c| matches!(c, Component::Prefix(_) | Component::RootDir))
                .collect();
            // El nombre real varía entre discos (`$RECYCLE.BIN`) y las rutas se
            // comparan enteras. Una carpeta por usuario; solo se lee la propia.
            std::fs::read_dir(raiz.join("$Recycle.Bin").canonicalize().ok()?)
                .ok()?
                .flatten()
                .find_map(|d| por_identidad(&d.path(), o.id))
                .map(|p| Lugar {
                    info: info(&p),
                    archivo: Some(p),
                })
        }

        fn describe(&self, _: &Path, _: &Path) -> bool {
            false
        }
    }

    /// En FAT y exFAT un archivo cambia de número al moverlo: una vez en la
    /// papelera no se podría saber cuál es ni prometer su vuelta.
    fn cambia_al_mover(ruta: &Path) -> bool {
        ruta.parent()
            .and_then(|m| diskspace_platform::volumen(m).ok())
            .is_none_or(|v| v.sistema.contains("fat"))
    }

    /// `$Rxxxxxx.ext` se describe en `$Ixxxxxx.ext`.
    fn info(p: &Path) -> Option<PathBuf> {
        let n = p.file_name()?.to_str()?.strip_prefix("$R")?;
        Some(p.with_file_name(format!("$I{n}")))
    }

    /// `ERROR_ALREADY_EXISTS`.
    fn repetido(e: &trash::Error) -> bool {
        matches!(e, trash::Error::Os { code, .. } if *code as u32 == 0x8007_00B7)
    }

    fn fallo(e: trash::Error) -> Fallo {
        let codigo = match &e {
            trash::Error::Os { code, .. } => *code as u32,
            _ => 0,
        };
        // Códigos de `sherrors.h` y de `winerror.h`.
        let m = match codigo {
            0x8027_0027 | 0x8027_0028 | 0x8007_0020 => M::EnUso,
            0x8027_0035..=0x8027_003A => M::SinPapelera,
            0x8027_0002 | 0x8027_0021 | 0x8027_0022 | 0x8007_0005 => M::SinPermiso,
            0x8027_0023 | 0x8007_0002 | 0x8007_0003 => M::Desaparecido,
            0x8027_0032 | 0x8007_0070 => M::DiscoLleno,
            _ => M::Otro,
        };
        Fallo::con(m, e)
    }
}

#[cfg(target_os = "macos")]
mod so {
    use super::*;
    use objc2_foundation::{NSFileManager, NSURL};

    pub(crate) struct Sistema;

    impl Sistema {
        pub(crate) fn nueva(_: &Contexto) -> Self {
            Self
        }
    }

    impl Papelera for Sistema {
        fn disponible(&self, _: &Path) -> bool {
            true
        }

        fn enviar(
            &self,
            o: Objetivo<'_>,
            registrar: &mut dyn FnMut(&Lugar) -> R<()>,
            paso: &dyn Fn(Paso),
        ) -> R<Lugar> {
            registrar(&Lugar::default())?;
            paso(Paso::Registrado);
            if diskspace_platform::describir(o.ruta)?.id != o.id {
                return Err(M::Cambiado.into());
            }
            let url = NSURL::from_file_path(o.ruta)
                .ok_or_else(|| Fallo::con(M::Otro, "macOS no admite esta ruta"))?;
            let mut quedo = None;
            NSFileManager::defaultManager()
                .trashItemAtURL_resultingItemURL_error(&url, Some(&mut quedo))
                .map_err(|e| {
                    // NSCocoaErrorDomain: 513 sin permiso, 3328 sin papelera.
                    let m = match e.code() {
                        4 => M::Desaparecido,
                        513 => M::SinPermiso,
                        3328 => M::SinPapelera,
                        _ => M::Otro,
                    };
                    Fallo::con(m, e.localizedDescription())
                })?;
            paso(Paso::Movido);
            let archivo = quedo
                .and_then(|u| u.to_file_path())
                .ok_or_else(|| Fallo::con(M::SinRastro, "macOS no dice dónde lo ha dejado"))?;
            match identidad(&archivo) {
                Some(id) if id == o.id => Ok(Lugar {
                    archivo: Some(archivo),
                    info: None,
                }),
                Some(id) => {
                    crate::mover::mover(&archivo, o.ruta, id)?;
                    Err(M::Cambiado.into())
                }
                None => Err(M::SinRastro.into()),
            }
        }

        fn buscar(&self, o: Objetivo<'_>) -> Option<Lugar> {
            let casa = diskspace_platform::equipo::personal()?.join(".Trash");
            let usuario = rustix::process::getuid().as_raw().to_string();
            let otras = o
                .ruta
                .ancestors()
                .map(|a| a.join(".Trashes").join(&usuario));
            std::iter::once(casa)
                .chain(otras)
                .find_map(|d| por_identidad(&d, o.id))
                .map(|p| Lugar {
                    archivo: Some(p),
                    info: None,
                })
        }

        fn describe(&self, _: &Path, _: &Path) -> bool {
            false
        }
    }
}
