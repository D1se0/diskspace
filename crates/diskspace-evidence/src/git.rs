//! Estado de un repositorio leyendo sus archivos, sin ejecutar `git`: un
//! repositorio ajeno puede traer configuración que lance programas.

use diskspace_core::{EstadoEvidencia as E, EstadoGit, Evidencia, TipoEvidencia as T};
use std::path::Path;

/// Se dejan de mirar archivos a partir de aquí.
const MAXIMO: u32 = 20_000;

/// Estado de un repositorio. `None` si no lo es.
#[must_use]
pub fn estado(ruta: &Path) -> Option<EstadoGit> {
    let git = ruta.join(".git");
    if !git.is_dir() {
        return None;
    }
    Some(EstadoGit {
        cambios: std::fs::read(git.join("index"))
            .ok()
            .and_then(|b| cambiados(&b, ruta)),
        subido: subido(&git),
    })
}

pub(crate) fn evidencia(ruta: &Path) -> Option<Evidencia> {
    let EstadoGit { cambios, subido } = estado(ruta)?;
    let e = |s| Evidencia::nueva(T::ProyectoActivo, s);
    Some(match (cambios, subido) {
        (Some(n), _) if n > 0 => e(E::EnContra).con(
            format!("Repositorio Git: {n} archivos parecen tener cambios sin confirmar."),
            format!("Git repository: {n} files seem to have uncommitted changes."),
        ),
        (_, Some(false)) => e(E::EnContra).con(
            "Repositorio Git: la rama actual no coincide con la última copia conocida del servidor.",
            "Git repository: the current branch does not match the last known copy on the server.",
        ),
        (Some(_), Some(true)) => e(E::AFavor).con(
            "Repositorio Git: no he visto cambios en los archivos que sigue, y la rama actual coincide con el servidor. No he buscado archivos sin seguimiento ni otras ramas.",
            "Git repository: I saw no changes in tracked files, and the current branch matches the server. I did not look for untracked files or other branches.",
        ),
        _ => e(E::NoComprobable).con("Repositorio Git: no he podido leer todo su estado.", "Git repository: I could not read its full state."),
    })
}

/// Archivos cuyo tamaño o fecha no coincide con lo que anotó Git.
fn cambiados(b: &[u8], raiz: &Path) -> Option<u32> {
    let u32_en = |i: usize| {
        b.get(i..i + 4)
            .and_then(|x| x.try_into().ok())
            .map(u32::from_be_bytes)
    };
    if b.get(..4)? != b"DIRC" {
        return None;
    }
    let version = u32_en(4)?;
    let n = u32_en(8)?;
    // La versión 4 comprime las rutas.
    if !(2..=3).contains(&version) || n > MAXIMO {
        return None;
    }
    let mut i = 12;
    let mut distintos = 0;
    for _ in 0..n {
        let (segundos, modo, bytes) = (u32_en(i + 8)?, u32_en(i + 24)?, u32_en(i + 36)?);
        let marcas = u16::from_be_bytes(b.get(i + 60..i + 62)?.try_into().ok()?);
        let inicio = i + 62 + if marcas & 0x4000 != 0 { 2 } else { 0 };
        let largo = b.get(inicio..)?.iter().position(|c| *c == 0)?;
        let nombre = std::str::from_utf8(&b[inicio..inicio + largo]).ok()?;
        // Relleno con nulos hasta múltiplo de 8, al menos uno.
        i += (inicio + largo - i + 8) & !7;
        let submodulo = modo & 0o170_000 == 0o160_000;
        if submodulo || nombre.split('/').any(|p| p == "..") || nombre.starts_with('/') {
            continue;
        }
        let igual = raiz.join(nombre).symlink_metadata().is_ok_and(|m| {
            let s = m
                .modified()
                .ok()
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| d.as_secs());
            m.len() & u64::from(u32::MAX) == u64::from(bytes)
                && s.is_some_and(|s| s & u64::from(u32::MAX) == u64::from(segundos))
        });
        distintos += u32::from(!igual);
    }
    Some(distintos)
}

/// ¿La rama actual coincide con `origin`? `None` si no se puede saber.
fn subido(git: &Path) -> Option<bool> {
    let cabeza = std::fs::read_to_string(git.join("HEAD")).ok()?;
    let rama = cabeza.trim().strip_prefix("ref: refs/heads/")?.to_owned();
    if rama.split('/').any(|p| p == "..") {
        return None;
    }
    let empaquetadas = std::fs::read_to_string(git.join("packed-refs")).unwrap_or_default();
    let leer = |r: String| {
        std::fs::read_to_string(git.join(&r))
            .ok()
            .map(|s| s.trim().to_owned())
            .or_else(|| {
                empaquetadas.lines().find_map(|l| {
                    l.split_once(' ')
                        .filter(|(_, n)| *n == r)
                        .map(|(h, _)| h.to_owned())
                })
            })
    };
    let local = leer(format!("refs/heads/{rama}"))?;
    // Sin copia en un servidor, todo está solo aquí.
    Some(leer(format!("refs/remotes/origin/{rama}")).is_some_and(|r| r == local))
}

#[cfg(test)]
mod tests {
    use super::*;
    use diskspace_pruebas::{Caja, ejecutar};

    #[test]
    fn detecta_cambios_y_ramas_sin_subir() {
        let c = Caja::nueva().unwrap();
        c.archivo("r/a.txt", 10).unwrap();
        c.archivo("r/sub/b.txt", 20).unwrap();
        let r = c.ruta().join("r");
        let git = |args: &[&str]| {
            let mut v = vec![
                "-C".as_ref(),
                r.as_os_str(),
                "-c".as_ref(),
                "user.name=p".as_ref(),
                "-c".as_ref(),
                "user.email=p@example.org".as_ref(),
            ];
            v.extend(args.iter().map(std::ffi::OsStr::new));
            ejecutar("git", &v).is_ok_and(|s| s.status.success())
        };
        if !git(&["init", "-q", "-b", "main"]) {
            eprintln!("omitida: no hay git");
            return;
        }
        assert!(git(&["add", "."]) && git(&["commit", "-q", "-m", "x"]));
        let ver = || evidencia(&r).unwrap();
        assert!(
            ver().detalle.unwrap().es.contains("no coincide"),
            "nunca se ha subido"
        );
        assert!(git(&["update-ref", "refs/remotes/origin/main", "main"]));
        assert_eq!(ver().estado, E::AFavor);
        assert!(git(&["pack-refs", "--all"]));
        assert_eq!(ver().estado, E::AFavor, "referencias empaquetadas");
        c.archivo("r/sub/b.txt", 21).unwrap();
        let e = ver();
        assert_eq!(e.estado, E::EnContra);
        assert!(e.detalle.unwrap().es.contains("1 archivos"));
    }

    #[test]
    fn un_indice_roto_no_rompe_nada() {
        for b in [
            &b""[..],
            b"DIRC",
            b"DIRC\0\0\0\x02\0\0\0\x05abc",
            b"DIRC\0\0\0\x04\0\0\0\x01",
        ] {
            assert_eq!(cambiados(b, Path::new("/")), None);
        }
    }
}
