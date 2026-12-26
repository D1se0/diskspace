//! Informe del análisis en un archivo: HTML, CSV o JSON.
//!
//! Con las rutas ocultas no sale ningún nombre elegido por la persona: ni
//! rutas, ni carpetas, ni archivos. Solo tipos, tamaños y veredictos.

use crate::limpieza::{R, descargas, rechazo};
use crate::{Resultado, Sesion};
use diskspace_classify::CATALOGO;
use diskspace_clean::{celda, guardar_nuevo};
use diskspace_core::{Categoria, FormatoInforme, Unidades, Veredicto, Zona, ruta_visible};
use diskspace_scan::RAIZ;
use serde::Serialize;
use std::fmt::Write;

/// Filas del HTML; los otros formatos las llevan todas.
const FILAS: usize = 300;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Parte {
    nombre: String,
    zona: Zona,
    categoria: Categoria,
    veredicto: Veredicto,
    en_disco: u64,
    recuperable: u64,
    recuperable_es_maximo: bool,
    elementos: u32,
    /// `None` si se ocultan.
    ruta: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Informe {
    version: u32,
    /// Cuándo se analizó, en ISO 8601.
    analizado: String,
    raiz: Option<String>,
    en_disco: u64,
    total: Option<u64>,
    libre: Option<u64>,
    parcial: bool,
    sin_leer: usize,
    rutas_ocultas: bool,
    partes: Vec<Parte>,
}

impl Sesion {
    /// Guarda un informe del análisis en Descargas y devuelve su ruta.
    ///
    /// # Errors
    /// Si no hay análisis o no se puede escribir.
    pub fn informe(&self, f: FormatoInforme, ocultar: bool, ingles: bool) -> R<String> {
        let t = self.texto_informe(f, ocultar, ingles)?;
        let ext = match f {
            FormatoInforme::Html => "html",
            FormatoInforme::Csv => "csv",
            FormatoInforme::Json => "json",
        };
        let p = guardar_nuevo(&descargas()?, "diskspace-informe", ext, &t)?;
        Ok(ruta_visible(&p))
    }

    /// El informe como texto.
    ///
    /// # Errors
    /// Si no hay análisis.
    pub fn texto_informe(&self, f: FormatoInforme, ocultar: bool, ingles: bool) -> R<String> {
        let i = self
            .con_resultado(|r| Some(reunir(r, ocultar, ingles)))
            .ok_or_else(|| rechazo("no hay ningún análisis"))?;
        Ok(match f {
            FormatoInforme::Json => serde_json::to_string_pretty(&i).map_err(rechazo)? + "\n",
            FormatoInforme::Csv => csv(&i),
            FormatoInforme::Html => html(&i, ingles),
        })
    }
}

fn reunir(r: &Resultado, ocultar: bool, ingles: bool) -> Informe {
    let a = &r.analisis.arbol;
    let mut partes: Vec<Parte> = r
        .modelo
        .unidades()
        .filter(|u| u.0.en_disco > 0)
        .map(|(c, nodo, regla)| {
            // El nombre de una regla describe; cualquier otro lo eligió alguien.
            let regla = regla.map(|i| &CATALOGO.reglas[i]);
            let propio = regla.is_none_or(|x| {
                let t = &CATALOGO.textos[&x.text];
                x.app.contains("{nombre}")
                    || t.es.name.contains("{nombre}")
                    || t.en.name.contains("{nombre}")
            });
            let nombre = if ocultar && propio {
                categoria(c.categoria, ingles).to_owned()
            } else if let Some(x) = regla.filter(|_| ocultar) {
                let t = &CATALOGO.textos[&x.text];
                let (t, app) = if ingles {
                    (&t.en, x.app_en.as_ref().unwrap_or(&x.app))
                } else {
                    (&t.es, &x.app)
                };
                t.name.replace("{app}", app)
            } else if ingles {
                c.nombre.en.clone()
            } else {
                c.nombre.es.clone()
            };
            Parte {
                nombre,
                zona: c.zona,
                categoria: c.categoria,
                veredicto: c.veredicto,
                en_disco: c.en_disco,
                recuperable: c.recuperable,
                recuperable_es_maximo: c.recuperable_es_maximo,
                elementos: c.elementos,
                ruta: (!ocultar).then(|| ruta_visible(&a.ruta(nodo))),
            }
        })
        .collect();
    partes.sort_by_key(|p| std::cmp::Reverse(p.en_disco));
    let e = r.analisis.espacio;
    Informe {
        version: 1,
        analizado: jiff::Timestamp::from_second(r.analizado)
            .map(|t| t.to_string())
            .unwrap_or_default(),
        raiz: (!ocultar).then(|| ruta_visible(a.raiz())),
        en_disco: a.ver(RAIZ).total.en_disco,
        total: e.map(|e| e.total),
        libre: e.map(|e| e.total.saturating_sub(e.usado)),
        parcial: r.analisis.cancelado,
        sin_leer: r.analisis.problemas.len(),
        rutas_ocultas: ocultar,
        partes,
    }
}

fn simple(v: &impl Serialize) -> String {
    serde_json::to_string(v)
        .unwrap_or_default()
        .trim_matches('"')
        .to_owned()
}

fn csv(i: &Informe) -> String {
    let mut s =
        String::from("nombre,zona,categoria,veredicto,bytes,recuperable,elementos,ruta\r\n");
    for p in &i.partes {
        let campos = [
            celda(&p.nombre),
            simple(&p.zona),
            simple(&p.categoria),
            simple(&p.veredicto),
            p.en_disco.to_string(),
            p.recuperable.to_string(),
            p.elementos.to_string(),
            celda(p.ruta.as_deref().unwrap_or_default()),
        ];
        s.push_str(&campos.join(","));
        s.push_str("\r\n");
    }
    s
}

/// Un nombre de archivo puede contener cualquier cosa, también HTML.
fn escapar(s: &str) -> String {
    let mut r = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => r.push_str("&amp;"),
            '<' => r.push_str("&lt;"),
            '>' => r.push_str("&gt;"),
            '"' => r.push_str("&quot;"),
            '\'' => r.push_str("&#39;"),
            c => r.push(c),
        }
    }
    r
}

const ESTILO: &str = "body{font:16px/1.5 system-ui,sans-serif;color:#1d1a16;background:#f4f0e8;max-width:70rem;margin:2.5rem auto;padding:0 1.5rem}h1{font-size:2rem;line-height:1.1;margin:0}table{border-collapse:collapse;width:100%;margin:1rem 0 2.5rem}th,td{text-align:left;padding:.45rem .75rem .45rem 0;border-bottom:1px solid #cfc6b6;vertical-align:top;overflow-wrap:anywhere}thead th{border-bottom:2px solid #1d1a16}td.n,th.n{text-align:right;white-space:nowrap;font-variant-numeric:tabular-nums}small{color:#5c5347}@media(prefers-color-scheme:dark){body{color:#efe9dd;background:#1b1916}th,td{border-color:#4a443b}thead th{border-color:#efe9dd}small{color:#b9b0a1}}";

fn html(i: &Informe, en: bool) -> String {
    let u = Unidades::del_sistema();
    let t = |es: &'static str, en_: &'static str| if en { en_ } else { es };
    let tam = |n: u64| {
        let s = u.escribir(n);
        if en { s.replace(',', ".") } else { s }
    };
    let titulo = t("Qué ocupa el disco", "What is using the disk");
    let mut s = format!(
        "<!doctype html>\n<html lang=\"{}\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width\"><meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; style-src 'unsafe-inline'\"><title>{titulo}</title><style>{ESTILO}</style></head><body>\n<h1>{titulo}</h1>\n",
        t("es", "en")
    );
    let _ = writeln!(
        s,
        "<p>{}{}</p>",
        i.raiz
            .as_ref()
            .map_or_else(String::new, |r| format!("{} · ", escapar(r))),
        i.analizado.replace('T', " ").replace('Z', " UTC")
    );
    let _ = write!(
        s,
        "<p>{} <strong>{}</strong>.",
        t("Lo analizado ocupa", "What was scanned takes"),
        tam(i.en_disco)
    );
    if let (Some(total), Some(libre)) = (i.total, i.libre) {
        let _ = write!(
            s,
            " {} {} {} {}.",
            t("Quedan libres", "There are"),
            tam(libre),
            t("de", "free out of"),
            tam(total)
        );
    }
    s.push_str("</p>\n");
    if i.parcial {
        let _ = writeln!(
            s,
            "<p><strong>{}</strong></p>",
            t(
                "El análisis se detuvo antes de acabar: faltan datos.",
                "The scan stopped before finishing: data is missing."
            )
        );
    }
    if i.sin_leer > 0 {
        let _ = writeln!(
            s,
            "<p>{} {}</p>",
            i.sin_leer,
            t(
                "ubicaciones no se pudieron leer y no están contadas.",
                "locations could not be read and are not counted."
            )
        );
    }
    if i.rutas_ocultas {
        let _ = writeln!(
            s,
            "<p><small>{}</small></p>",
            t(
                "Este informe no incluye rutas ni nombres de tus archivos.",
                "This report does not include paths or names of your files."
            )
        );
    }
    let _ = writeln!(
        s,
        "<h2>{}</h2>\n<table><thead><tr><th scope=\"col\">{}</th><th scope=\"col\" class=\"n\">{}</th><th scope=\"col\" class=\"n\">{}</th></tr></thead><tbody>",
        t("Por veredicto", "By verdict"),
        t("Veredicto", "Verdict"),
        t("Ocupa", "Takes"),
        t("Se recuperaría", "Would be freed")
    );
    for v in [
        Veredicto::Listo,
        Veredicto::Regenerable,
        Veredicto::DecideTu,
        Veredicto::EnUso,
        Veredicto::Protegido,
    ] {
        let suyas = || i.partes.iter().filter(|p| p.veredicto == v);
        let gana = if v >= Veredicto::EnUso {
            "—".into()
        } else {
            let hasta = suyas().any(|p| p.recuperable_es_maximo);
            let n = tam(suyas().map(|p| p.recuperable).sum());
            if hasta {
                format!("{} {n}", t("hasta", "up to"))
            } else {
                n
            }
        };
        let _ = writeln!(
            s,
            "<tr><th scope=\"row\">{}</th><td class=\"n\">{}</td><td class=\"n\">{gana}</td></tr>",
            veredicto(v, en),
            tam(suyas().map(|p| p.en_disco).sum())
        );
    }
    let _ = writeln!(
        s,
        "</tbody></table>\n<h2>{}</h2>\n<table><thead><tr><th scope=\"col\">{}</th><th scope=\"col\">{}</th><th scope=\"col\">{}</th><th scope=\"col\" class=\"n\">{}</th></tr></thead><tbody>",
        t("De mayor a menor", "Largest first"),
        t("Qué es", "What it is"),
        t("Tipo", "Type"),
        t("Veredicto", "Verdict"),
        t("Ocupa", "Takes")
    );
    for p in i.partes.iter().take(FILAS) {
        let ruta = p.ruta.as_ref().map_or_else(String::new, |r| {
            format!("<br><small>{}</small>", escapar(r))
        });
        let _ = writeln!(
            s,
            "<tr><td><bdi>{}</bdi>{ruta}</td><td>{}</td><td>{}</td><td class=\"n\">{}</td></tr>",
            escapar(&p.nombre),
            categoria(p.categoria, en),
            veredicto(p.veredicto, en),
            tam(p.en_disco)
        );
    }
    s.push_str("</tbody></table>\n");
    if let Some(resto) = i.partes.get(FILAS..).filter(|r| !r.is_empty()) {
        let _ = writeln!(
            s,
            "<p>{} {} {}: {}.</p>",
            t("Y", "And"),
            resto.len(),
            t("más pequeñas", "smaller ones"),
            tam(resto.iter().map(|p| p.en_disco).sum())
        );
    }
    s.push_str("</body></html>\n");
    s
}

fn veredicto(v: Veredicto, en: bool) -> &'static str {
    let (es, x) = match v {
        Veredicto::Listo => ("Listo para retirar", "Ready to remove"),
        Veredicto::Regenerable => ("Regenerable con coste", "Can be recreated at a cost"),
        Veredicto::DecideTu => ("Decide tú", "You decide"),
        Veredicto::EnUso => ("En uso o con dependencias", "In use or depended on"),
        Veredicto::Protegido => ("Protegido", "Protected"),
    };
    if en { x } else { es }
}

fn categoria(c: Categoria, en: bool) -> &'static str {
    use Categoria as C;
    let (es, x) = match c {
        C::Sistema => ("Sistema", "System"),
        C::Aplicaciones => ("Aplicaciones", "Applications"),
        C::DatosApps => ("Datos de programas", "Program data"),
        C::Caches => ("Cachés", "Caches"),
        C::Temporales => ("Temporales", "Temporary files"),
        C::Registros => ("Registros", "Logs"),
        C::ActualizacionesAntiguas => ("Actualizaciones antiguas", "Old updates"),
        C::Papelera => ("Papelera", "Trash"),
        C::Descargas => ("Descargas e instaladores", "Downloads and installers"),
        C::Documentos => ("Documentos", "Documents"),
        C::Fotos => ("Fotos", "Photos"),
        C::Video => ("Vídeo", "Video"),
        C::Audio => ("Audio", "Audio"),
        C::Comprimidos => ("Archivos comprimidos", "Archives"),
        C::CopiasSeguridad => ("Copias de seguridad", "Backups"),
        C::MaquinasVirtuales => ("Máquinas virtuales", "Virtual machines"),
        C::Contenedores => ("Contenedores", "Containers"),
        C::DependenciasDesarrollo => ("Dependencias de desarrollo", "Development dependencies"),
        C::ArtefactosCompilacion => ("Compilación", "Build output"),
        C::Juegos => ("Juegos", "Games"),
        C::ModelosIa => ("Modelos de IA", "AI models"),
        C::BasesDatos => ("Bases de datos", "Databases"),
        C::Correo => ("Correo", "Mail"),
        C::Nube => ("Nube", "Cloud"),
        C::Duplicados => ("Duplicados", "Duplicates"),
        C::Desconocido => ("Sin reconocer", "Not recognised"),
    };
    if en { x } else { es }
}
