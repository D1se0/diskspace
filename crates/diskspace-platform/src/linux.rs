pub(crate) use crate::unix::{abrir_contenido, espacio, nombre_desde_bytes, numero_enlaces};
use crate::{Entrada, Volumen, unix};
use std::ffi::OsString;
use std::io;
use std::os::unix::ffi::OsStringExt;
use std::path::{Path, PathBuf};

pub(crate) fn leer_carpeta(
    ruta: &Path,
    recibir: &mut dyn FnMut(io::Result<Entrada>) -> bool,
) -> io::Result<()> {
    unix::leer_carpeta(ruta, recibir, |_| false)
}

pub(crate) fn describir(ruta: &Path) -> io::Result<Entrada> {
    let m = ruta.symlink_metadata()?;
    Ok(unix::entrada(
        ruta.file_name().unwrap_or_default().to_owned(),
        &m,
        false,
    ))
}

pub(crate) fn volumen(ruta: &Path) -> io::Result<Volumen> {
    Ok(interpretar(&std::fs::read("/proc/self/mountinfo")?, ruta))
}

/// Discos de verdad: los que montan un dispositivo, una sola vez cada uno.
pub(crate) fn volumenes() -> Vec<PathBuf> {
    let datos = std::fs::read("/proc/self/mountinfo").unwrap_or_default();
    let mut vistos = std::collections::HashSet::new();
    let mut v = Vec::new();
    for linea in datos.split(|b| *b == b'\n') {
        let campos: Vec<&[u8]> = linea.split(|b| *b == b' ').collect();
        let Some(guion) = campos.iter().position(|c| *c == b"-") else {
            continue;
        };
        let (Some(punto), Some(origen)) = (campos.get(4), campos.get(guion + 2)) else {
            continue;
        };
        let punto = PathBuf::from(OsString::from_vec(desescapar(punto)));
        let real = origen.starts_with(b"/dev/") && !origen.starts_with(b"/dev/loop");
        // Un archivo suelto montado, como en los contenedores, no es un volumen.
        if real && punto.is_dir() && !punto.starts_with("/boot") && vistos.insert(origen.to_vec()) {
            v.push(punto);
        }
    }
    if !v.iter().any(|p| p == Path::new("/")) {
        v.insert(0, "/".into());
    }
    v
}

/// Interpreta `mountinfo`. Un subvolumen de Btrfs no es un montaje, así que
/// se recorre con normalidad aunque cambie su número de dispositivo.
fn interpretar(datos: &[u8], ruta: &Path) -> Volumen {
    let mut v = Volumen::default();
    let mut mejor = 0;
    for linea in datos.split(|b| *b == b'\n') {
        let campos: Vec<&[u8]> = linea.split(|b| *b == b' ').collect();
        let Some(guion) = campos.iter().position(|c| *c == b"-") else {
            continue;
        };
        let (Some(punto), Some(tipo)) = (campos.get(4), campos.get(guion + 1)) else {
            continue;
        };
        let punto = PathBuf::from(OsString::from_vec(desescapar(punto)));
        if punto != ruta && punto.starts_with(ruta) {
            v.montajes.push(punto);
        } else if ruta.starts_with(&punto) && punto.as_os_str().len() >= mejor {
            // Con montajes superpuestos en el mismo punto manda el último.
            mejor = punto.as_os_str().len();
            v.sistema = String::from_utf8_lossy(tipo).to_lowercase();
            v.es_raiz = punto == ruta;
        }
    }
    v
}

/// El núcleo escribe los espacios y otros caracteres como `\040` en octal.
fn desescapar(s: &[u8]) -> Vec<u8> {
    let mut r = Vec::with_capacity(s.len());
    let mut i = 0;
    while i < s.len() {
        let octal = s
            .get(i + 1..i + 4)
            .filter(|d| s[i] == b'\\' && d.iter().all(|c| (b'0'..=b'7').contains(c)));
        if let Some(d) = octal {
            r.push(
                d.iter()
                    .fold(0u8, |n, c| n.wrapping_mul(8).wrapping_add(c - b'0')),
            );
            i += 4;
        } else {
            r.push(s[i]);
            i += 1;
        }
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    const EJEMPLO: &[u8] = b"22 1 8:1 / / rw - ext4 /dev/sda1 rw\n\
        23 22 0:5 / /proc rw shared:1 - proc proc rw\n\
        24 22 8:2 / /home rw - btrfs /dev/sda2 rw\n\
        25 24 8:3 / /home/mi\\040disco rw - xfs /dev/sdb rw\n";

    #[test]
    fn la_raiz_no_entra_en_otros_montajes() {
        let v = interpretar(EJEMPLO, Path::new("/"));
        assert_eq!(
            (v.sistema.as_str(), v.es_raiz, v.montajes.len()),
            ("ext4", true, 3)
        );
        assert!(!v.comparte_bloques());
    }

    #[test]
    fn una_carpeta_usa_su_montaje_mas_cercano() {
        let v = interpretar(EJEMPLO, Path::new("/home/ana"));
        assert_eq!(
            (v.sistema.as_str(), v.es_raiz, v.montajes.len()),
            ("btrfs", false, 0)
        );
        assert!(v.comparte_bloques());
        let v = interpretar(EJEMPLO, Path::new("/home"));
        assert_eq!(v.montajes, [PathBuf::from("/home/mi disco")]);
    }

    #[test]
    fn un_prefijo_de_texto_no_es_un_padre() {
        let v = interpretar(EJEMPLO, Path::new("/home2"));
        assert_eq!(v.sistema, "ext4");
    }
}
