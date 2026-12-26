//! Texto para mostrar. Los bytes originales nunca se modifican; solo su vista.

use std::ffi::OsStr;
use std::fmt::Write;
use std::path::Path;

/// Escribe un nombre sin que pueda alterar la pantalla: los controles, las
/// marcas bidireccionales y los bytes no válidos quedan visibles.
#[must_use]
pub fn nombre_visible(nombre: &OsStr) -> String {
    let mut r = String::with_capacity(nombre.len());
    for trozo in nombre.as_encoded_bytes().utf8_chunks() {
        for c in trozo.valid().chars() {
            let oculto = matches!(c, '\u{200B}'..='\u{200F}' | '\u{2028}'..='\u{202E}' | '\u{2060}'..='\u{2069}' | '\u{FEFF}' | '\u{061C}');
            if c == '\n' {
                r.push_str("\\n");
            } else if c.is_control() || oculto {
                let _ = write!(r, "\\u{{{:X}}}", u32::from(c));
            } else {
                r.push(c);
            }
        }
        for b in trozo.invalid() {
            let _ = write!(r, "\\x{b:02X}");
        }
    }
    r
}

/// Una ruta para mostrar: sin el prefijo `\\\\?\\` que Windows usa por dentro.
#[must_use]
pub fn ruta_visible(ruta: &Path) -> String {
    let s = nombre_visible(ruta.as_os_str());
    if cfg!(windows) { sin_prefijo(s) } else { s }
}

fn sin_prefijo(s: String) -> String {
    if let Some(r) = s.strip_prefix(r"\\?\UNC\") {
        return format!(r"\\{r}");
    }
    match s.strip_prefix(r"\\?\") {
        // Solo si queda una ruta con letra de unidad: `Volume{…}` necesita el prefijo.
        Some(r) if r.as_bytes().get(1) == Some(&b':') => r.to_owned(),
        _ => s,
    }
}

/// Cómo se expresan los tamaños.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unidades {
    /// 1 kB = 1000 bytes: macOS y la mayoría de escritorios Linux.
    Decimales,
    /// 1 KB = 1024 bytes, con el rótulo que usa Windows.
    Binarias,
}

impl Unidades {
    /// La convención del sistema para el que se ha compilado.
    #[must_use]
    pub fn del_sistema() -> Self {
        if cfg!(windows) {
            Self::Binarias
        } else {
            Self::Decimales
        }
    }

    /// Formatea con tres cifras significativas y coma decimal.
    #[must_use]
    #[allow(clippy::cast_precision_loss)]
    pub fn escribir(self, bytes: u64) -> String {
        let base: f64 = if self == Self::Decimales {
            1000.0
        } else {
            1024.0
        };
        let mut n = bytes as f64;
        let mut i = 0;
        // 999,5 ya se redondearía a 1000.
        while n >= base.min(999.5) && i < 5 {
            n /= base;
            i += 1;
        }
        let u = ["B", "KB", "MB", "GB", "TB", "PB"][i];
        let cifras = if i == 0 || n >= 99.95 {
            0
        } else if n >= 9.995 {
            1
        } else {
            2
        };
        format!("{n:.cifras$} {u}").replace('.', ",")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_nombre_hostil_no_controla_la_pantalla() {
        assert_eq!(
            nombre_visible(OsStr::new("a\nb\u{1b}[31m\u{202E}gpj.exe")),
            "a\\nb\\u{1B}[31m\\u{202E}gpj.exe"
        );
        assert_eq!(nombre_visible(OsStr::new("مرحبا 日本 🪨")), "مرحبا 日本 🪨");
    }

    #[cfg(unix)]
    #[test]
    fn los_bytes_no_validos_se_ven() {
        use std::os::unix::ffi::OsStrExt;
        assert_eq!(nombre_visible(OsStr::from_bytes(b"caf\xe9")), "caf\\xE9");
    }

    #[test]
    fn las_rutas_largas_se_muestran_sin_prefijo() {
        for (de, a) in [
            (r"\\?\C:\Users", r"C:\Users"),
            (r"\\?\UNC\nas\fotos", r"\\nas\fotos"),
            (r"\\?\Volume{1}\", r"\\?\Volume{1}\"),
            (r"C:\a", r"C:\a"),
        ] {
            assert_eq!(sin_prefijo(de.into()), a);
            // En Linux una barra invertida es un carácter más del nombre.
            assert_eq!(
                ruta_visible(Path::new(de)),
                if cfg!(windows) { a } else { de }
            );
        }
    }

    #[test]
    fn tamanos() {
        let d = Unidades::Decimales;
        assert_eq!(d.escribir(0), "0 B");
        assert_eq!(d.escribir(999), "999 B");
        assert_eq!(d.escribir(14_200_000_000), "14,2 GB");
        assert_eq!(d.escribir(999_999), "1,00 MB");
        assert_eq!(d.escribir(20_000_000_000_000), "20,0 TB");
        assert_eq!(Unidades::Binarias.escribir(1024 * 1024), "1,00 MB");
        assert!(d.escribir(u64::MAX).ends_with("PB"));
    }
}
