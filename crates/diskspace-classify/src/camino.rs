//! Rutas normalizadas para comparar. Nunca se usan para abrir nada.

use diskspace_scan::{Arbol, Indice};
use std::path::Path;
use unicode_normalization::UnicodeNormalization;

/// Sistema cuyas normas de nombres se aplican.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum So {
    Linux,
    MacOs,
    Windows,
}

impl So {
    /// El sistema en el que se ejecuta.
    #[must_use]
    pub fn actual() -> Self {
        if cfg!(windows) {
            Self::Windows
        } else if cfg!(target_os = "macos") {
            Self::MacOs
        } else {
            Self::Linux
        }
    }

    /// Un componente comparable: sin mayúsculas donde no cuentan.
    #[must_use]
    pub fn nombre(self, s: &str) -> String {
        if self == Self::Linux {
            return s.to_owned();
        }
        let s = if s.is_ascii() {
            s.to_ascii_lowercase()
        } else {
            s.nfc().collect::<String>().to_lowercase()
        };
        if self == Self::Windows {
            // Windows ignora los puntos y espacios finales.
            return s.trim_end_matches(['.', ' ']).to_owned();
        }
        s
    }

    /// Divide y normaliza: quita `\\?\`, resuelve `.` y `..`.
    #[must_use]
    pub fn partes(self, ruta: &str) -> Vec<String> {
        let mut s = ruta.to_owned();
        if self == Self::Windows {
            s = s.replace('/', "\\");
            for p in [r"\\?\", r"\\.\", r"\??\"] {
                if let Some(r) = s.strip_prefix(p) {
                    s = r.to_owned();
                    break;
                }
            }
        }
        let sep = if self == Self::Windows { '\\' } else { '/' };
        let mut r: Vec<String> = Vec::new();
        for p in s.split(sep) {
            match p {
                "" | "." => {}
                ".." => {
                    // En Windows no se puede subir por encima de la unidad.
                    if self != Self::Windows || r.len() > 1 {
                        r.pop();
                    }
                }
                p => r.push(self.nombre(p)),
            }
        }
        r
    }
}

/// Dónde está cada cosa en este equipo.
#[derive(Debug, Clone)]
pub struct Contexto {
    /// Sistema.
    pub so: So,
    /// Carpeta personal.
    pub personal: Vec<String>,
    /// Variables que usan las reglas: `local`, `descargas`…
    pub variables: Vec<(&'static str, Vec<String>)>,
    /// Carpetas que un servicio sincroniza.
    pub nubes: Vec<Vec<String>>,
}

impl Contexto {
    /// Contexto con las ubicaciones habituales del sistema.
    #[must_use]
    pub fn habitual(so: So, personal: &str) -> Self {
        let p = so.partes(personal);
        let en = |s: &str| {
            let mut v = p.clone();
            v.extend(s.split('/').map(|x| so.nombre(x)));
            v
        };
        Self {
            so,
            variables: vec![
                ("local", en("AppData/Local")),
                ("roaming", en("AppData/Roaming")),
                ("descargas", en("Downloads")),
                ("documentos", en("Documents")),
                ("escritorio", en("Desktop")),
                ("imagenes", en("Pictures")),
                (
                    "videos",
                    en(if so == So::MacOs { "Movies" } else { "Videos" }),
                ),
                ("musica", en("Music")),
            ],
            nubes: [
                "Dropbox",
                "Google Drive",
                "Nextcloud",
                "Library/Mobile Documents",
                "Library/CloudStorage",
            ]
            .map(en)
            .into(),
            personal: p,
        }
    }

    /// Cambia una variable, por ejemplo con lo que dice `user-dirs.dirs`.
    pub fn fijar(&mut self, nombre: &str, ruta: &Path) {
        let partes = self.so.partes(&ruta.to_string_lossy());
        // Si alguien apunta «Descargas» a su carpeta personal, no es una zona aparte.
        if self.personal.starts_with(&partes) {
            return;
        }
        if let Some(v) = self.variables.iter_mut().find(|v| v.0 == nombre) {
            v.1 = partes;
        }
    }

    /// Expande `~` y `{variable}` en el patrón de una regla.
    pub(crate) fn expandir(&self, patron: &str) -> Vec<String> {
        let (base, resto) = match patron.split_once('/') {
            Some((b, r)) => (b, r),
            None => (patron, ""),
        };
        let mut v = if base == "~" {
            self.personal.clone()
        } else if let Some(n) = base
            .strip_prefix('{')
            .and_then(|b| b.strip_suffix('}'))
            .filter(|n| *n != "nombre")
        {
            self.variables
                .iter()
                .find(|v| v.0 == n)
                .map(|v| v.1.clone())
                .unwrap_or_default()
        } else if base.is_empty() {
            Vec::new()
        } else {
            vec![self.so.nombre(base)]
        };
        v.extend(
            resto
                .split('/')
                .filter(|p| !p.is_empty())
                .map(|p| self.so.nombre(p)),
        );
        v
    }

    /// Partes normalizadas de un nodo del árbol.
    #[must_use]
    pub fn de_nodo(&self, a: &Arbol, i: Indice) -> Vec<String> {
        self.so.partes(&a.ruta(i).to_string_lossy())
    }
}

/// Compara con un patrón donde `*` vale por un componente.
pub(crate) fn encaja(patron: &[String], ruta: &[String]) -> bool {
    patron.len() == ruta.len()
        && patron
            .iter()
            .zip(ruta)
            .all(|(p, r)| p == "*" || p == r || unidad(p, r))
}

/// `*:` vale por cualquier letra de unidad.
fn unidad(p: &str, r: &str) -> bool {
    p == "*:" && r.len() == 2 && r.ends_with(':')
}
