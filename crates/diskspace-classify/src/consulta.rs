//! El lenguaje de búsqueda: palabras sueltas y filtros `clave:valor`.
//!
//! Lo que no se entiende no se aplica y se devuelve en `dudas`: es mejor
//! enseñar de más y decirlo que esconder algo sin explicación.

use diskspace_core::{Categoria, Unidades, Veredicto};
use std::cmp::Ordering;

const DIA: i64 = 86_400;

/// Qué se compara con un número.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Limite {
    /// `Greater` pide más que `valor`; `Less`, menos.
    pub sentido: Ordering,
    pub igual: bool,
    pub valor: u64,
}

impl Limite {
    pub(crate) fn cumple(self, n: u64) -> bool {
        let o = n.cmp(&self.valor);
        o == self.sentido || (self.igual && o == Ordering::Equal)
    }
}

/// Una condición. Todas deben cumplirse.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Filtro {
    /// El nombre contiene este texto, ya plegado.
    Nombre(String),
    /// La ruta contiene este texto, ya plegado.
    Ruta(String),
    /// En bytes.
    Tamano(Limite),
    /// En segundos sin cambios.
    Edad(Limite),
    Tipo(Categoria),
    Carpeta(bool),
    Veredicto(Veredicto),
}

/// Lo que se ha entendido de un texto.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Peticion {
    /// Condición, y si se pide lo contrario.
    pub(crate) filtros: Vec<(Filtro, bool)>,
    /// Trozos que no se han entendido.
    pub dudas: Vec<String>,
}

impl Peticion {
    /// Interpreta el texto. Nunca falla.
    #[must_use]
    pub fn leer(texto: &str, u: Unidades) -> Self {
        let mut p = Self::default();
        for t in trozos(texto) {
            let (resto, no) = match t.texto.strip_prefix('-') {
                Some(r) if !t.literal && !r.is_empty() => (r, true),
                _ => (t.texto.as_str(), false),
            };
            let f = match resto.split_once(':').filter(|_| !t.literal) {
                Some((clave, valor)) => filtro(&plegar(clave), valor, u),
                None => Some(Filtro::Nombre(plegar(resto))),
            };
            match f {
                Some(f) => p.filtros.push((f, no)),
                None => p.dudas.push(t.texto),
            }
        }
        p
    }

    /// No pide nada.
    #[must_use]
    pub fn vacia(&self) -> bool {
        self.filtros.is_empty()
    }

    /// Las carpetas solo salen si se piden por su nombre o por su tipo: con
    /// `tamaño:>1GB` a secas saldrían todas las que contienen a otras.
    pub(crate) fn con_carpetas(&self) -> bool {
        self.filtros
            .iter()
            .any(|(f, no)| !no && matches!(f, Filtro::Nombre(_) | Filtro::Carpeta(true)))
    }
}

struct Trozo {
    texto: String,
    /// Empieza por comillas: no puede ser un filtro.
    literal: bool,
}

/// Separa por espacios, salvo entre comillas.
fn trozos(s: &str) -> Vec<Trozo> {
    let mut v = Vec::new();
    let mut t = Trozo {
        texto: String::new(),
        literal: false,
    };
    let mut dentro = false;
    for c in s.chars() {
        match c {
            '"' | '«' | '»' | '“' | '”' => {
                t.literal |= t.texto.is_empty() && !dentro;
                dentro = !dentro;
            }
            c if c.is_whitespace() && !dentro => {
                v.push(std::mem::replace(
                    &mut t,
                    Trozo {
                        texto: String::new(),
                        literal: false,
                    },
                ));
            }
            c => t.texto.push(c),
        }
    }
    v.push(t);
    v.retain(|t| !t.texto.trim().is_empty());
    v
}

/// Minúsculas y sin tildes, para que «ano» encuentre «Año».
pub(crate) fn plegar(s: &str) -> String {
    if s.is_ascii() {
        return s.to_ascii_lowercase();
    }
    use unicode_normalization::UnicodeNormalization;
    use unicode_normalization::char::is_combining_mark;
    s.nfd()
        .filter(|c| !is_combining_mark(*c))
        .flat_map(char::to_lowercase)
        .collect()
}

fn filtro(clave: &str, valor: &str, u: Unidades) -> Option<Filtro> {
    let v = plegar(valor);
    if v.is_empty() {
        return None;
    }
    match clave {
        "nombre" | "name" => Some(Filtro::Nombre(v)),
        "ruta" | "en" | "path" | "in" => Some(Filtro::Ruta(v.replace('\\', "/"))),
        "tamano" | "size" => limite(&v, |n, x| bytes(n, x, u)).map(Filtro::Tamano),
        "edad" | "age" => limite(&v, tiempo).map(Filtro::Edad),
        "tipo" | "type" | "kind" => tipo(&v),
        "veredicto" | "verdict" => veredicto(&v).map(Filtro::Veredicto),
        _ => None,
    }
}

/// `>1GB`, `<=500MB`. Un número a secas pide eso o más.
fn limite(v: &str, unidad: impl Fn(f64, &str) -> Option<f64>) -> Option<Limite> {
    let sin = |p: &str| v.strip_prefix(p);
    let (sentido, igual, resto) = if let Some(r) = sin(">=").or_else(|| sin("≥")) {
        (Ordering::Greater, true, r)
    } else if let Some(r) = sin("<=").or_else(|| sin("≤")) {
        (Ordering::Less, true, r)
    } else if let Some(r) = sin(">") {
        (Ordering::Greater, false, r)
    } else if let Some(r) = sin("<") {
        (Ordering::Less, false, r)
    } else {
        (Ordering::Greater, true, v)
    };
    let corte = resto
        .find(|c: char| !(c.is_ascii_digit() || c == '.' || c == ','))
        .unwrap_or(resto.len());
    let (n, x) = resto.split_at(corte);
    let n: f64 = n.replace(',', ".").parse().ok()?;
    let valor = unidad(n, x.trim())?;
    // Un valor mayor se queda en el máximo: `as` satura.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let valor = valor.round() as u64;
    Some(Limite {
        sentido,
        igual,
        valor,
    })
}

/// Un tamaño como `20GB`, sin comparador.
#[must_use]
pub fn leer_tamano(s: &str, u: Unidades) -> Option<u64> {
    let v = plegar(s.trim()).replace(' ', "");
    limite(&v, |n, x| bytes(n, x, u))
        .filter(|l| v.starts_with(|c: char| c.is_ascii_digit()) && l.valor > 0)
        .map(|l| l.valor)
}

fn bytes(n: f64, x: &str, u: Unidades) -> Option<f64> {
    let (x, base) = match x.strip_suffix("ib") {
        Some(r) => (r, 1024f64),
        None => (
            x.strip_suffix('b').unwrap_or(x),
            if u == Unidades::Binarias {
                1024.0
            } else {
                1000.0
            },
        ),
    };
    let i = ["", "k", "m", "g", "t"].iter().position(|p| *p == x)?;
    Some(n * base.powi(i32::try_from(i).ok()?))
}

fn tiempo(n: f64, x: &str) -> Option<f64> {
    let dias = match x {
        "d" | "dia" | "dias" | "day" | "days" => 1.0,
        "s" | "sem" | "semana" | "semanas" | "w" | "week" | "weeks" => 7.0,
        "m" | "mes" | "meses" | "mo" | "month" | "months" => 30.44,
        "a" | "ano" | "anos" | "y" | "year" | "years" => 365.25,
        _ => return None,
    };
    #[allow(clippy::cast_precision_loss)]
    let dia = DIA as f64;
    Some(n * dias * dia)
}

fn tipo(v: &str) -> Option<Filtro> {
    use Categoria as C;
    Some(Filtro::Tipo(match v {
        "carpeta" | "carpetas" | "folder" | "folders" => return Some(Filtro::Carpeta(true)),
        "archivo" | "archivos" | "file" | "files" => return Some(Filtro::Carpeta(false)),
        "foto" | "fotos" | "imagen" | "imagenes" | "photo" | "photos" | "image" | "images" => {
            C::Fotos
        }
        "video" | "videos" => C::Video,
        "audio" | "musica" | "music" => C::Audio,
        "documento" | "documentos" | "document" | "documents" => C::Documentos,
        "comprimido" | "comprimidos" | "archive" | "archives" | "zip" => C::Comprimidos,
        "instalador" | "instaladores" | "installer" | "installers" => C::Descargas,
        "cache" | "caches" => C::Caches,
        "registro" | "registros" | "log" | "logs" => C::Registros,
        "temporal" | "temporales" | "temp" | "temporary" => C::Temporales,
        "dependencias" | "dependencies" => C::DependenciasDesarrollo,
        "compilacion" | "build" => C::ArtefactosCompilacion,
        "modelo" | "modelos" | "model" | "models" => C::ModelosIa,
        "maquina" | "maquinas" | "vm" => C::MaquinasVirtuales,
        "bd" | "base" | "bases" | "db" | "database" => C::BasesDatos,
        "copia" | "copias" | "backup" | "backups" => C::CopiasSeguridad,
        "desconocido" | "unknown" => C::Desconocido,
        _ => return None,
    }))
}

fn veredicto(v: &str) -> Option<Veredicto> {
    use Veredicto as V;
    Some(match v {
        "listo" | "ready" => V::Listo,
        "regenerable" => V::Regenerable,
        "decide" | "decide-tu" | "you-decide" => V::DecideTu,
        "uso" | "en-uso" | "in-use" => V::EnUso,
        "protegido" | "protected" => V::Protegido,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn leer(s: &str) -> Peticion {
        Peticion::leer(s, Unidades::Decimales)
    }

    #[test]
    fn el_ejemplo_del_encargo() {
        let p = leer("tipo:video tamaño:>1GB edad:>6m");
        assert!(p.dudas.is_empty() && !p.con_carpetas());
        let mas = |valor| Limite {
            sentido: Ordering::Greater,
            igual: false,
            valor,
        };
        assert_eq!(
            p.filtros,
            [
                (Filtro::Tipo(Categoria::Video), false),
                (Filtro::Tamano(mas(1_000_000_000)), false),
                (Filtro::Edad(mas(15_780_096)), false),
            ]
        );
    }

    #[test]
    fn palabras_comillas_y_negaciones() {
        let p = leer(r#"Año "mis cosas" -tipo:foto ruta:Proyectos -viejo "tipo:video""#);
        assert_eq!(
            p.filtros,
            [
                (Filtro::Nombre("ano".into()), false),
                (Filtro::Nombre("mis cosas".into()), false),
                (Filtro::Tipo(Categoria::Fotos), true),
                (Filtro::Ruta("proyectos".into()), false),
                (Filtro::Nombre("viejo".into()), true),
                (Filtro::Nombre("tipo:video".into()), false),
            ]
        );
        assert!(p.con_carpetas());
        assert_eq!(
            leer("ruta:\"Mis fotos\"").filtros[0].0,
            Filtro::Ruta("mis fotos".into())
        );
    }

    #[test]
    fn lo_que_no_se_entiende_se_dice() {
        let p = leer("tipo:naves tamaño:grande color:rojo edad:>6lunas hola tamaño:");
        assert_eq!(
            p.dudas,
            [
                "tipo:naves",
                "tamaño:grande",
                "color:rojo",
                "edad:>6lunas",
                "tamaño:"
            ]
        );
        assert_eq!(p.filtros.len(), 1);
        assert!(leer("  ").vacia());
    }

    #[test]
    fn tamanos() {
        let l = |s, u| leer_tamano(s, u);
        assert_eq!(l("20GB", Unidades::Decimales), Some(20_000_000_000));
        assert_eq!(l("20 GB", Unidades::Binarias), Some(20 << 30));
        assert_eq!(l("1,5 gib", Unidades::Decimales), Some(3 << 29));
        for s in ["", "0", ">1GB", "GB", "-5GB", "1XB", "1.2.3GB"] {
            assert_eq!(l(s, Unidades::Decimales), None, "{s}");
        }
        assert_eq!(
            l("99999999999999999999TB", Unidades::Decimales),
            Some(u64::MAX)
        );
    }

    proptest! {
        /// Ningún texto hace fallar al lector, y nada se pierde en silencio.
        #[test]
        fn cualquier_texto_se_lee(s in "\\PC{0,80}") {
            let p = leer(&s);
            prop_assert_eq!(p.filtros.len() + p.dudas.len(), trozos(&s).len());
        }

        #[test]
        fn cualquier_filtro_se_lee(
            c in prop::sample::select(vec!["tipo", "tamaño", "size", "edad", "age", "ruta", "veredicto", "x"]),
            v in "[<>=≥]{0,2}[0-9.,]{0,25}[a-zñé]{0,4}"
        ) {
            let p = leer(&format!("{c}:{v}"));
            prop_assert_eq!(p.filtros.len() + p.dudas.len(), 1);
        }
    }
}
