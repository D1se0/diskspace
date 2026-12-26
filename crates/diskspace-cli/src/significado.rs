//! `capas` y `explain`: el mismo núcleo que usa la app.

use diskspace_core::{
    Consulta, EstadoEvidencia, Orden, TipoEvidencia, Unidades, Veredicto, Zona, ruta_visible,
};
use diskspace_sesion::Sesion;
use serde_json::json;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;

pub(crate) fn escribir(s: &str) {
    // Con `| head` la tubería se cierra antes: no es un error.
    let _ = std::io::stdout().lock().write_all(s.as_bytes());
}

pub(crate) fn analizada(ruta: &Path) -> Result<(Arc<Sesion>, bool), String> {
    let s = Arc::new(Sesion::nueva());
    let c = Arc::clone(&s);
    if let Err(e) = ctrlc::set_handler(move || c.cancelar()) {
        eprintln!("Aviso: Ctrl+C no mostrará resultados parciales ({e})");
    }
    let r = s
        .analizar(ruta, &mut |_| {})
        .map_err(|e| format!("{}: {e}", ruta_visible(ruta)))?;
    if r.problemas > 0 {
        eprintln!(
            "No pude leer {} ubicaciones: los resultados pueden estar incompletos.",
            r.problemas
        );
    }
    Ok((s, r.cancelado))
}

pub(crate) fn fallo(e: &str) -> ExitCode {
    eprintln!("{e}");
    ExitCode::from(2)
}

pub(crate) const fn veredicto(v: Veredicto) -> &'static str {
    match v {
        Veredicto::Listo => "Listo para retirar",
        Veredicto::Regenerable => "Regenerable con coste",
        Veredicto::DecideTu => "Decide tú",
        Veredicto::EnUso => "En uso o con dependencias",
        Veredicto::Protegido => "Protegido",
    }
}

const fn zona(z: Zona) -> &'static str {
    match z {
        Zona::Desarrollo => "Desarrollo",
        Zona::FotosVideo => "Fotos y vídeo",
        Zona::Aplicaciones => "Aplicaciones",
        Zona::Sistema => "Sistema",
        Zona::Juegos => "Juegos",
        Zona::Descargas => "Descargas",
        Zona::Documentos => "Documentos",
    }
}

pub(crate) fn capas(ruta: Option<PathBuf>, json: bool, maximo: usize) -> ExitCode {
    use std::fmt::Write;
    let Some(ruta) = ruta.or_else(std::env::home_dir) else {
        return fallo("No encuentro la carpeta personal: indica una ruta.");
    };
    let (s, cancelado) = match analizada(&ruta) {
        Ok(x) => x,
        Err(e) => return fallo(&e),
    };
    let q = Consulta {
        orden: Orden::EnDisco,
        desc: true,
        desde: 0,
        cuantos: u32::try_from(maximo).unwrap_or(1000),
        veredicto: None,
    };
    let mut zonas: Vec<_> = s.resumen().into_iter().map(|z| z.zona).collect();
    zonas.sort_by_key(|z| std::cmp::Reverse(z.en_disco));
    let propuesta = s.propuesta();
    if json {
        let z: Vec<_> = zonas
            .iter()
            .map(|z| json!({ "zona": z.zona, "enDisco": z.en_disco, "capas": s.hijos(z.id, &q) }))
            .collect();
        let j = json!({ "version": 1, "cancelado": cancelado, "disco": s.disco(), "propuesta": propuesta, "zonas": z });
        escribir(&(serde_json::to_string_pretty(&j).unwrap_or_default() + "\n"));
    } else {
        let u = Unidades::del_sistema();
        let mut t = String::new();
        for z in &zonas {
            let _ = writeln!(t, "{} · {}", zona(z.zona), u.escribir(z.en_disco));
            let p = s.hijos(z.id, &q);
            for c in &p.capas {
                let _ = writeln!(
                    t,
                    "{:>10}  {:<26} {}",
                    u.escribir(c.en_disco),
                    veredicto(c.veredicto),
                    c.nombre.es
                );
            }
            let resto = p.total as usize - p.capas.len();
            if resto > 0 {
                let bytes = z.en_disco - p.capas.iter().map(|c| c.en_disco).sum::<u64>();
                let _ = writeln!(t, "{:>10}  y {resto} más", u.escribir(bytes));
            }
            t.push('\n');
        }
        let hasta = if propuesta.iter().any(|c| c.recuperable_es_maximo) {
            "hasta "
        } else {
            ""
        };
        let _ = writeln!(
            t,
            "Listo para retirar: {hasta}{}",
            u.escribir(propuesta.iter().map(|c| c.recuperable).sum())
        );
        escribir(&t);
    }
    if cancelado {
        ExitCode::from(130)
    } else {
        ExitCode::SUCCESS
    }
}

const fn comprobacion(t: TipoEvidencia) -> &'static str {
    match t {
        TipoEvidencia::Proteccion => "Protección",
        TipoEvidencia::Abierto => "Abierto por un programa",
        TipoEvidencia::Propietario => "Programa que lo instaló",
        TipoEvidencia::Referencia => "Referencias",
        TipoEvidencia::ProyectoActivo => "Actividad del proyecto",
        TipoEvidencia::Regenerable => "Se puede volver a crear",
        TipoEvidencia::Nube => "Nube",
        TipoEvidencia::CopiaUnica => "Otras copias",
        TipoEvidencia::Antiguedad => "Antigüedad",
    }
}

/// Ruta completa. El último nombre no se resuelve: si es un enlace, se trata el enlace.
pub(crate) fn real(ruta: &Path) -> Result<PathBuf, String> {
    std::path::absolute(ruta)
        .and_then(|r| match (r.parent(), r.file_name()) {
            (Some(m), Some(n)) => Ok(m.canonicalize()?.join(n)),
            _ => r.canonicalize(),
        })
        .and_then(|r| r.symlink_metadata().map(|_| r))
        .map_err(|e| format!("{}: {e}", ruta_visible(ruta)))
}

pub(crate) fn explicar(ruta: &Path, json: bool) -> ExitCode {
    use std::fmt::Write;
    let real = match real(ruta) {
        Ok(r) => r,
        Err(e) => return fallo(&e),
    };
    // Muchas reglas miran a los vecinos: se analiza la carpeta que lo contiene.
    let Some(madre) = real.parent() else {
        return fallo("Es la raíz de un volumen: está protegida.");
    };
    let (s, _) = match analizada(madre) {
        Ok(x) => x,
        Err(e) => return fallo(&e),
    };
    let Some((c, f)) = s.explicar(&real) else {
        return fallo(&format!(
            "{}: está protegida o no se ha podido leer.",
            ruta_visible(&real)
        ));
    };
    if json {
        escribir(
            &(serde_json::to_string_pretty(&json!({ "version": 1, "capa": c, "ficha": f }))
                .unwrap_or_default()
                + "\n"),
        );
        return ExitCode::SUCCESS;
    }
    let u = Unidades::del_sistema();
    let mut t = format!("{}\n{}\n\n", c.nombre.es, f.ruta);
    let _ = writeln!(t, "{}\n", veredicto(f.veredicto));
    let gano = match (f.veredicto, c.recuperable_es_maximo) {
        (Veredicto::EnUso | Veredicto::Protegido, _) => {
            "Nada: no se puede retirar desde Diskspace.".to_owned()
        }
        (_, true) => format!("Hasta {}.", u.escribir(c.recuperable)),
        (_, false) => format!("Unos {}.", u.escribir(c.recuperable)),
    };
    for (p, r) in [
        ("¿Qué es?", &f.que_es.es),
        ("¿Quién lo creó y quién lo usa?", &f.propietario.es),
        ("¿Qué pasa si lo borro?", &f.si_se_borra.es),
        ("¿Puedo recuperarlo?", &f.recuperar.es),
        ("¿Cuánto espacio gano?", &gano),
    ] {
        let _ = writeln!(t, "{p}\n  {r}");
    }
    t.push_str("\nQué he comprobado\n");
    for e in &f.evidencias {
        let estado = match e.estado {
            EstadoEvidencia::AFavor => "a favor",
            EstadoEvidencia::EnContra => "en contra",
            EstadoEvidencia::NoComprobable => "no comprobable",
        };
        let d = e
            .detalle
            .as_ref()
            .map(|d| format!(". {}", d.es))
            .unwrap_or_default();
        let _ = writeln!(t, "  {}: {estado}{d}", comprobacion(e.tipo));
    }
    if let Some(h) = &f.herramienta {
        let _ = writeln!(t, "\nHerramienta oficial: {h}");
    }
    if let Some(x) = &f.fuente {
        let _ = writeln!(t, "Fuente: {x}");
    }
    escribir(&t);
    ExitCode::SUCCESS
}
