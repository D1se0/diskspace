//! `plan --free`, `buscar`, `duplicados`, `proyectos`, `crecido`, `ignorar`,
//! `ignorados` e `informe`.

use crate::limpieza::{abrir, como_json, mostrar, rechazado};
use crate::significado::{analizada, escribir, fallo, real, veredicto};
use diskspace_core::{
    Busqueda, Comparacion, Copias, Coste, FormatoInforme, Orden, Reunion, Unidades,
};
use diskspace_sesion::{Sesion, leer_tamano};
use serde_json::json;
use std::fmt::Write;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

/// Formato del informe.
#[derive(Clone, Copy, clap::ValueEnum)]
pub(crate) enum Formato {
    /// Para leer en el navegador
    Html,
    /// Para una hoja de cálculo
    Csv,
    /// Para otros programas
    Json,
}

/// Analiza una carpeta, por defecto la personal. Si se cancela, no sigue.
fn mirar(ruta: Option<PathBuf>) -> Result<Arc<Sesion>, ExitCode> {
    let ruta = ruta
        .or_else(std::env::home_dir)
        .ok_or_else(|| fallo("No encuentro la carpeta personal: indica una ruta."))?;
    match analizada(&ruta) {
        Ok((s, false)) => {
            abrir(&s);
            Ok(s)
        }
        Ok((_, true)) => Err(ExitCode::from(130)),
        Err(e) => Err(fallo(&e)),
    }
}

fn hasta(si: bool) -> &'static str {
    if si { "hasta " } else { "" }
}

fn leer(s: &str) -> Result<u64, ExitCode> {
    leer_tamano(s, Unidades::del_sistema())
        .ok_or_else(|| fallo(&format!("No entiendo «{s}» como tamaño. Prueba con 20GB.")))
}

const fn coste(c: Coste) -> &'static str {
    match c {
        Coste::Nada => "sin coste",
        Coste::Descarga => "volver a descargar",
        Coste::Trabajo => "volver a generar",
        Coste::Mucho => "recuperarlo lleva tiempo",
    }
}

fn contar_reunion(r: &Reunion) -> String {
    let u = Unidades::del_sistema();
    let mut t = String::new();
    for e in &r.elegidos {
        let _ = writeln!(
            t,
            "{:>10}  {:<26} {:<26} {}\n{:12}{}",
            u.escribir(e.capa.recuperable),
            veredicto(e.capa.veredicto),
            coste(e.coste),
            e.ruta,
            "",
            e.porque.es
        );
    }
    let _ = write!(
        t,
        "\nPedías {}. Reúno {}{}",
        u.escribir(r.objetivo),
        hasta(r.es_maximo),
        u.escribir(r.reunido)
    );
    if r.reunido >= r.objetivo {
        t.push_str(" sin tocar nada personal.\n");
    } else {
        t.push_str(": no llego sin tocar cosas que solo puedes decidir tú.\n");
        if r.con_herramienta > 0 {
            let _ = writeln!(
                t,
                "Otros {} se limpian con su propio programa: diskspace capas",
                u.escribir(r.con_herramienta)
            );
        }
        let _ = writeln!(
            t,
            "Hay {} que tienes que mirar tú: diskspace buscar veredicto:decide",
            u.escribir(r.personal)
        );
    }
    t
}

pub(crate) fn plan_por_cantidad(free: &str, ruta: Option<PathBuf>, json: bool) -> ExitCode {
    let (objetivo, s) = match leer(free).and_then(|n| Ok((n, mirar(ruta)?))) {
        Ok(x) => x,
        Err(c) => return c,
    };
    let Some(r) = s.reunir(objetivo) else {
        return fallo("No hay ningún análisis.");
    };
    let ids: Vec<u32> = r.elegidos.iter().map(|e| e.capa.id).collect();
    let plan = if ids.is_empty() {
        None
    } else {
        match s.planificar(&ids) {
            Ok(p) => Some(p),
            Err(r) => return rechazado(&r),
        }
    };
    if json {
        let j = json!({ "version": 1, "propuesta": r, "plan": plan });
        escribir(&(serde_json::to_string_pretty(&j).unwrap_or_default() + "\n"));
    } else {
        escribir(&contar_reunion(&r));
        if let Some(p) = &plan {
            escribir(&format!("\n{}", mostrar(p)));
        }
    }
    // 1 si no se llega: un script lo puede distinguir.
    ExitCode::from(u8::from(r.reunido < r.objetivo))
}

pub(crate) fn buscar(texto: &[String], en: Option<PathBuf>, json: bool, maximo: u32) -> ExitCode {
    let s = match mirar(en) {
        Ok(s) => s,
        Err(c) => return c,
    };
    let r = s.buscar(&Busqueda {
        texto: texto.join(" "),
        orden: Orden::EnDisco,
        desc: true,
        desde: 0,
        cuantos: maximo,
    });
    for d in &r.dudas {
        eprintln!("No entiendo «{d}»: no lo he aplicado.");
    }
    if json {
        como_json("resultados", &r);
        return ExitCode::SUCCESS;
    }
    let u = Unidades::del_sistema();
    let mut t = String::new();
    for h in &r.hallazgos {
        let _ = writeln!(
            t,
            "{:>10}  {:<26} {}{}{}",
            u.escribir(h.capa.en_disco),
            veredicto(h.capa.veredicto),
            h.lugar,
            std::path::MAIN_SEPARATOR,
            h.capa.nombre.es
        );
    }
    let resto = r.total as usize - r.hallazgos.len();
    if r.total == 0 {
        t.push_str("Nada coincide.\n");
    } else if resto > 0 {
        let _ = writeln!(t, "{:>10}  y {resto} más", "");
    }
    escribir(&t);
    ExitCode::SUCCESS
}

fn contar_copias(c: &Copias) -> String {
    let u = Unidades::del_sistema();
    let mut t = String::new();
    for g in &c.grupos {
        let _ = writeln!(t, "{} × {}", g.copias.len(), u.escribir(g.bytes));
        for (n, x) in g.copias.iter().enumerate() {
            let _ = writeln!(
                t,
                "  {} {}",
                if n == 0 { "se queda" } else { "sobra   " },
                x.ruta
            );
        }
    }
    let _ = writeln!(
        t,
        "\n{} grupos. Dejando una copia de cada se recuperarían {}{}.",
        c.total,
        hasta(c.es_maximo),
        u.escribir(c.sobrante)
    );
    if c.es_maximo {
        t.push_str("Este disco puede compartir bloques entre copias: quizá sea menos.\n");
    }
    if c.sin_leer > 0 {
        let _ = writeln!(t, "No pude comparar {} archivos.", c.sin_leer);
    }
    if c.cancelado {
        t.push_str("Búsqueda detenida: puede haber más.\n");
    }
    t
}

pub(crate) fn duplicados(
    ruta: Option<PathBuf>,
    minimo: &str,
    planificar: bool,
    json: bool,
) -> ExitCode {
    let (minimo, s) = match leer(minimo).and_then(|n| Ok((n, mirar(ruta)?))) {
        Ok(x) => x,
        Err(c) => return c,
    };
    let c = match s.buscar_copias(minimo, &|_| ()) {
        Ok(c) => c,
        Err(r) => return rechazado(&r),
    };
    if !planificar || c.grupos.is_empty() {
        if json {
            como_json("duplicados", &c);
        } else {
            escribir(&contar_copias(&c));
        }
        return ExitCode::SUCCESS;
    }
    let ids: Vec<u32> = c
        .grupos
        .iter()
        .flat_map(|g| g.copias.iter().skip(1).map(|x| x.capa.id))
        .collect();
    match s.planificar_copias(&ids) {
        Ok(p) if json => como_json("plan", &p),
        Ok(p) => escribir(&mostrar(&p)),
        Err(r) => return rechazado(&r),
    }
    ExitCode::SUCCESS
}

pub(crate) fn proyectos(ruta: Option<PathBuf>, json: bool) -> ExitCode {
    let s = match mirar(ruta) {
        Ok(s) => s,
        Err(c) => return c,
    };
    let v = s.proyectos();
    if json {
        como_json("proyectos", &v);
        return ExitCode::SUCCESS;
    }
    let u = Unidades::del_sistema();
    let mut t = String::new();
    for p in &v {
        let git = match p.git {
            None => "sin Git".to_owned(),
            Some(g) => {
                let c = match g.cambios {
                    None => "cambios sin comprobar".to_owned(),
                    Some(0) => "sin cambios en lo que sigue Git".to_owned(),
                    Some(n) => format!("{n} archivos con cambios sin confirmar"),
                };
                let s = match g.subido {
                    None => "no sé si está en un servidor",
                    Some(true) => "la rama coincide con el servidor",
                    Some(false) => "la rama no coincide con el servidor",
                };
                format!("{c}; {s}")
            }
        };
        let _ = writeln!(t, "{} · {} · {git}", p.ruta, u.escribir(p.propio));
        for a in &p.artefactos {
            let _ = writeln!(
                t,
                "{:>10}  {:<26} {}: {}",
                u.escribir(a.capa.en_disco),
                veredicto(a.capa.veredicto),
                a.lugar,
                a.recuperar.es
            );
        }
    }
    if v.is_empty() {
        t.push_str("No he encontrado proyectos.\n");
    }
    escribir(&t);
    ExitCode::SUCCESS
}

fn contar_cambios(c: &Comparacion) -> String {
    let u = Unidades::del_sistema();
    let signo = |n: i64| {
        format!(
            "{}{}",
            if n < 0 { "−" } else { "+" },
            u.escribir(n.unsigned_abs())
        )
    };
    let mut t = String::new();
    for x in &c.cambios {
        let que = match (x.antes, x.ahora) {
            (None, _) => "  (nuevo)",
            (_, None) => "  (ya no está)",
            _ => "",
        };
        let _ = writeln!(t, "{:>10}  {}{que}", signo(x.diferencia), x.ruta);
    }
    let _ = writeln!(t, "{:>10}  en cambios pequeños", signo(c.resto));
    let _ = writeln!(
        t,
        "\nAntes {} · ahora {}",
        u.escribir(c.antes.en_disco),
        u.escribir(c.en_disco)
    );
    t
}

pub(crate) fn crecido(ruta: Option<PathBuf>, desde: Option<u32>, json: bool) -> ExitCode {
    let s = match mirar(ruta) {
        Ok(s) => s,
        Err(c) => return c,
    };
    s.recordar();
    let v = match s.fotos() {
        Ok(v) => v,
        Err(r) => return rechazado(&r),
    };
    let Some(id) = desde.or_else(|| v.first().map(|f| f.id)) else {
        if json {
            como_json("comparacion", &None::<Comparacion>);
        } else {
            escribir(
                "Es el primer análisis de esta carpeta. Ya está guardado: la próxima vez podré compararlo.\n",
            );
        }
        return ExitCode::SUCCESS;
    };
    match s.comparar(id) {
        Ok(c) if json => como_json("comparacion", &c),
        Ok(c) => {
            escribir(&contar_cambios(&c));
            if v.len() > 1 && desde.is_none() {
                escribir(&format!(
                    "Hay {} análisis guardados. Para usar otro: --desde N, con N entre {}\n",
                    v.len(),
                    v.iter()
                        .map(|f| f.id.to_string())
                        .collect::<Vec<_>>()
                        .join(", ")
                ));
            }
        }
        Err(r) => return rechazado(&r),
    }
    ExitCode::SUCCESS
}

pub(crate) fn ignorar(rutas: &[PathBuf]) -> ExitCode {
    let mut v = Vec::new();
    for r in rutas {
        match real(r) {
            Ok(x) => v.push(x),
            Err(e) => return fallo(&e),
        }
    }
    let s = Sesion::nueva();
    abrir(&s);
    match s.ignorar_rutas(&v) {
        Ok(()) => ExitCode::SUCCESS,
        Err(r) => rechazado(&r),
    }
}

pub(crate) fn ignorados(quitar: Option<u32>, json: bool) -> ExitCode {
    let s = Sesion::nueva();
    abrir(&s);
    if let Some(id) = quitar
        && let Err(r) = s.no_ignorar(id)
    {
        return rechazado(&r);
    }
    match s.ignorados() {
        Ok(v) if json => como_json("ignorados", &v),
        Ok(v) if v.is_empty() => escribir("No hay nada ignorado.\n"),
        Ok(v) => {
            let mut t = String::new();
            for i in v {
                let _ = writeln!(t, "{:>6}  {}", i.id, i.ruta);
            }
            t.push_str("Para volver a sugerir algo: diskspace ignorados --quitar N\n");
            escribir(&t);
        }
        Err(r) => return rechazado(&r),
    }
    ExitCode::SUCCESS
}

pub(crate) fn informe(
    ruta: Option<PathBuf>,
    formato: Formato,
    ocultar: bool,
    ingles: bool,
    guardar: bool,
) -> ExitCode {
    let s = match mirar(ruta) {
        Ok(s) => s,
        Err(c) => return c,
    };
    let f = match formato {
        Formato::Html => FormatoInforme::Html,
        Formato::Csv => FormatoInforme::Csv,
        Formato::Json => FormatoInforme::Json,
    };
    let r = if guardar {
        s.informe(f, ocultar, ingles).map(|r| r + "\n")
    } else {
        s.texto_informe(f, ocultar, ingles)
    };
    match r {
        Ok(t) => {
            escribir(&t);
            ExitCode::SUCCESS
        }
        Err(r) => rechazado(&r),
    }
}
