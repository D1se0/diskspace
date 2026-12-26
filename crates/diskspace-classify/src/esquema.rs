//! Formato de las reglas. Lo usan `build.rs` y el programa.

use diskspace_core::{Categoria, Veredicto, Zona};
use serde::Deserialize;
use std::collections::{BTreeMap, HashSet};

/// Textos de una clase de elemento en un idioma.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Texto {
    /// Nombre.
    pub name: String,
    /// Nombre cuando hay varios.
    pub group: Option<String>,
    /// Qué es.
    pub what: String,
    /// Qué pasa al borrarlo.
    pub if_deleted: String,
    /// Cómo se recupera.
    pub recover: String,
    /// Quién lo creó.
    pub owner: String,
}

/// Los dos idiomas.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bilingue {
    /// Español.
    pub es: Texto,
    /// Inglés.
    pub en: Texto,
}

/// Rutas por sistema.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Rutas {
    /// Los tres sistemas.
    pub all: Vec<String>,
    /// Linux.
    pub linux: Vec<String>,
    /// macOS.
    pub macos: Vec<String>,
    /// Windows.
    pub windows: Vec<String>,
}

/// Cuándo se aplica una regla.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Coincidencia {
    /// Rutas exactas; `*` vale por un nombre.
    pub paths: Option<Rutas>,
    /// Carpeta con este nombre en cualquier sitio.
    pub dir_name: Option<String>,
    /// Cualquier carpeta que cumpla `requires_inside`.
    pub any_dir: bool,
    /// Vecinos obligatorios.
    pub requires_sibling: Vec<String>,
    /// Basta con uno de estos vecinos.
    pub requires_any_sibling: Vec<String>,
    /// Contenido obligatorio.
    pub requires_inside: Vec<String>,
    /// Archivos con estas extensiones…
    pub extensions: Vec<String>,
    /// …dentro de esta carpeta.
    pub under: Option<String>,
}

/// Qué rebaja el veredicto.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Bloqueos {
    /// Un proceso lo tiene abierto.
    pub open_handles: bool,
    /// Cambió hace menos de estos minutos.
    pub modified_within_minutes: Option<u32>,
    /// Su proyecto cambió hace menos de estos días.
    pub active_days: Option<u32>,
    /// Sin ninguno de estos vecinos no se puede reproducir.
    pub lockfiles: Vec<String>,
}

/// Cómo se retira.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields, tag = "kind", rename_all = "kebab-case")]
pub enum Accion {
    /// A la papelera del sistema.
    #[default]
    Trash,
    /// Con la herramienta de quien lo creó.
    OfficialTool {
        /// Programa y argumentos, sin shell.
        command: Vec<String>,
    },
}

/// Casos que la propia regla debe cumplir.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Casos {
    /// `sistema:ruta + vecino > contenido`.
    pub r#match: Vec<String>,
    /// Rutas parecidas que no debe reconocer.
    pub no_match: Vec<String>,
    /// Bloqueos que deben rebajar el veredicto: `open`, `recent`, `active`, `no-lockfile`.
    pub blocked: Vec<String>,
}

/// Una regla.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Regla {
    /// Identificador estable.
    pub id: String,
    /// Versión.
    pub version: u32,
    /// Clave en `textos.toml`.
    pub text: String,
    /// Programa, para los textos.
    #[serde(default)]
    pub app: String,
    /// Lo mismo en inglés, si cambia.
    pub app_en: Option<String>,
    /// Orden, para los textos.
    #[serde(default)]
    pub cmd: String,
    /// Lo mismo en inglés, si cambia.
    pub cmd_en: Option<String>,
    /// Categoría.
    pub category: Categoria,
    /// Testigo, si no es el de su categoría.
    pub zone: Option<Zona>,
    /// Otras reglas pueden recortar trozos de dentro.
    #[serde(default)]
    pub container: bool,
    /// Veredicto sin bloqueos.
    pub base_verdict: Veredicto,
    /// La ubicación está confirmada en la fuente.
    #[serde(default = "si")]
    pub verified: bool,
    /// Documentación oficial.
    pub source: String,
    /// Cita literal de la fuente.
    pub quote: String,
    /// Cuándo se aplica.
    pub r#match: Coincidencia,
    /// Qué la frena.
    pub blockers: Bloqueos,
    /// Cómo se retira.
    #[serde(default)]
    pub action: Accion,
    /// Sus pruebas.
    pub tests: Casos,
}

fn si() -> bool {
    true
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Archivo {
    rule: Vec<Regla>,
}

/// Reglas y textos ya validados.
#[derive(Debug)]
pub struct Catalogo {
    /// Textos por clave.
    pub textos: BTreeMap<String, Bilingue>,
    /// Reglas, en orden de archivo.
    pub reglas: Vec<Regla>,
}

/// Lee y valida el catálogo.
///
/// # Errors
/// Una explicación con la regla que falla.
pub fn cargar(textos: &str, archivos: &[&str]) -> Result<Catalogo, String> {
    let textos: BTreeMap<String, Bilingue> =
        toml::from_str(textos).map_err(|e| format!("textos: {e}"))?;
    let mut reglas = Vec::new();
    for a in archivos {
        let a: Archivo = toml::from_str(a).map_err(|e| e.to_string())?;
        reglas.extend(a.rule);
    }
    let mut vistos = HashSet::new();
    for r in &reglas {
        validar(r, &textos).map_err(|e| format!("regla «{}»: {e}", r.id))?;
        if !vistos.insert(&r.id) {
            return Err(format!("regla «{}» repetida", r.id));
        }
    }
    Ok(Catalogo { textos, reglas })
}

fn validar(r: &Regla, textos: &BTreeMap<String, Bilingue>) -> Result<(), &'static str> {
    let m = &r.r#match;
    let t = textos.get(&r.text).ok_or("no existe ese texto")?;
    let exige = |ok: bool, e| if ok { Ok(()) } else { Err(e) };
    exige(r.version > 0, "la versión empieza en 1")?;
    exige(
        r.source.starts_with("https://") && !r.quote.is_empty(),
        "falta la fuente o la cita",
    )?;
    exige(
        r.verified || r.base_verdict != Veredicto::Listo,
        "sin verificar no puede ser «listo»",
    )?;
    exige(
        !r.container || r.base_verdict >= Veredicto::DecideTu,
        "un contenedor no puede retirarse entero",
    )?;
    let formas = [
        m.paths.is_some(),
        m.dir_name.is_some(),
        m.any_dir,
        !m.extensions.is_empty(),
    ];
    exige(
        formas.iter().filter(|x| **x).count() == 1,
        "debe usar una sola forma de coincidir",
    )?;
    exige(
        !m.any_dir || !m.requires_inside.is_empty(),
        "«any_dir» necesita «requires_inside»",
    )?;
    let vecinos = !m.requires_sibling.is_empty() || !m.requires_any_sibling.is_empty();
    exige(
        m.dir_name.is_none() || vecinos,
        "un nombre suelto no basta: necesita vecinos",
    )?;
    exige(
        m.extensions.is_empty() == m.under.is_none(),
        "«extensions» y «under» van juntos",
    )?;
    let c = &r.tests;
    exige(
        !c.r#match.is_empty() && !c.no_match.is_empty() && !c.blocked.is_empty(),
        "necesita un caso que coincide, uno que no y uno bloqueado",
    )?;
    let usa = |x: &str| {
        [&t.es, &t.en].iter().any(|t| {
            [&t.name, &t.what, &t.if_deleted, &t.recover, &t.owner]
                .iter()
                .any(|s| s.contains(x))
        })
    };
    exige(
        !usa("{app}") || !r.app.is_empty(),
        "el texto usa {app} y la regla no lo da",
    )?;
    exige(
        !usa("{cmd}") || !r.cmd.is_empty(),
        "el texto usa {cmd} y la regla no lo da",
    )?;
    let b = &r.blockers;
    for x in &c.blocked {
        let hay = match x.as_str() {
            "open" => b.open_handles,
            "recent" => b.modified_within_minutes.is_some(),
            "active" => b.active_days.is_some(),
            "no-lockfile" => !b.lockfiles.is_empty(),
            _ => false,
        };
        exige(
            hay,
            "un caso bloqueado no corresponde a ningún bloqueo de la regla",
        )?;
    }
    if let Accion::OfficialTool { command } = &r.action {
        exige(
            !command.is_empty(),
            "la herramienta oficial necesita una orden",
        )?;
        // Lo «listo» se promete como espacio que Diskspace puede recuperar.
        exige(
            r.base_verdict != Veredicto::Listo,
            "lo que limpia otra herramienta no puede estar listo",
        )?;
    }
    Ok(())
}
