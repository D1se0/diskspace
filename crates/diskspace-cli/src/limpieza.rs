//! `plan`, `apply`, `historial`, `restaurar` y `vaciar`.

use crate::significado::{analizada, escribir, fallo, real, veredicto};
use diskspace_core::{
    ElementoPlan, EstadoElemento as E, ModoLimpieza, MotivoLimpieza as M, Operacion, Plan, Rechazo,
    Unidades, ruta_visible,
};
use diskspace_sesion::{Formato, Sesion};
use serde::Serialize;
use serde_json::json;
use std::fmt::Write;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

/// Formato de la copia del historial.
#[derive(Clone, Copy, clap::ValueEnum)]
pub(crate) enum Copia {
    /// Todo, con las comprobaciones
    Json,
    /// Una fila por elemento
    Csv,
}

const fn motivo(m: M) -> &'static str {
    match m {
        M::Protegido => "está protegido o contiene algo protegido",
        M::EnUso => "está en uso",
        M::Cambiado => "ha cambiado desde que se revisó",
        M::Desaparecido => "ya no existe",
        M::Enlace => "es un enlace a otro sitio",
        M::OtroVolumen => "parte de su contenido está en otro disco",
        M::SinPapelera => "su disco no tiene papelera, o no cabe en ella",
        M::SinPermiso => "falta permiso",
        M::Herramienta => "se limpia con su propio programa",
        M::YaEnPapelera => "ya está en la papelera",
        M::Ilegible => "no se ha podido leer entero",
        M::DiscoLleno => "no queda espacio en el disco",
        M::DestinoOcupado => "hay otra cosa en su sitio original",
        M::Cancelado => "detenido antes de llegar a él",
        M::Interrumpido => "el programa se cerró antes de terminar",
        M::SinRastro => "ya no está en la papelera, o su disco no está conectado",
        M::SinCopia => "no he podido comprobar que quede otra copia idéntica",
        M::SinDisco => "su disco no está conectado",
        M::PersonalEnGrupo => {
            "es contenido tuyo: para borrar varios a la vez, añade --incluir-personal"
        }
        M::Otro => "ha fallado",
    }
}

const fn estado(e: E) -> &'static str {
    match e {
        E::Pendiente => "sin tocar",
        E::Moviendo | E::Restaurando | E::Borrando => "sin terminar",
        E::EnPapelera => "en la papelera",
        E::Restaurado => "restaurado",
        E::Borrado => "borrado para siempre",
        E::AMedias => "borrado en parte",
        E::Omitido => "se queda donde estaba",
        E::Perdido => "no lo encuentro",
    }
}

fn con_detalle(m: M, detalle: Option<&String>) -> String {
    detalle.map_or_else(|| motivo(m).into(), |d| format!("{} ({d})", motivo(m)))
}

pub(crate) fn rechazado(r: &Rechazo) -> ExitCode {
    fallo(&match (r.motivo, &r.detalle) {
        (M::Otro, Some(d)) => d.clone(),
        (m, d) => format!("No se ha hecho nada: {}.", con_detalle(m, d.as_ref())),
    })
}

pub(crate) fn como_json(clave: &str, v: &impl Serialize) {
    let j = json!({ "version": 1, clave: v });
    escribir(&(serde_json::to_string_pretty(&j).unwrap_or_default() + "\n"));
}

/// Cuenta lo que se haya encontrado al abrir el registro.
pub(crate) fn abrir(s: &Sesion) {
    let e = s.registro();
    if let Some(d) = e.danado {
        eprintln!("El historial estaba dañado. Lo he apartado en {d} y he empezado otro.");
    }
    for o in e.reconciliadas {
        eprintln!(
            "La operación {} se quedó a mitad. Ya la he comprobado con el disco: diskspace historial",
            o.id
        );
    }
}

fn detener_con_ctrl_c(s: &Arc<Sesion>) {
    let c = Arc::clone(s);
    if let Err(e) = ctrlc::set_handler(move || c.detener()) {
        eprintln!("Aviso: Ctrl+C no se detendrá entre elementos ({e})");
    }
}

pub(crate) fn plan(rutas: &[PathBuf], json: bool) -> ExitCode {
    let mut reales = Vec::new();
    for r in rutas {
        match real(r) {
            Ok(x) => reales.push(x),
            Err(e) => return fallo(&e),
        }
    }
    // Se analiza lo mínimo que las contiene a todas.
    let comun = reales.first().and_then(|r| {
        r.ancestors()
            .skip(1)
            .find(|a| reales.iter().all(|x| x.starts_with(a) && x != a))
    });
    let Some(comun) = comun else {
        return fallo("Es la raíz de un volumen: está protegida.");
    };
    let s = match analizada(comun) {
        Ok((s, false)) => s,
        Ok((_, true)) => return ExitCode::from(130),
        Err(e) => return fallo(&e),
    };
    abrir(&s);
    let mut ids = Vec::new();
    for r in &reales {
        match s.explicar(r) {
            Some((c, _)) => ids.push(c.id),
            None => {
                return fallo(&format!(
                    "{}: está protegida o no se ha podido leer.",
                    ruta_visible(r)
                ));
            }
        }
    }
    match s.planificar(&ids) {
        Ok(p) if json => como_json("plan", &p),
        Ok(p) => escribir(&mostrar(&p)),
        Err(r) => return rechazado(&r),
    }
    ExitCode::SUCCESS
}

pub(crate) fn mostrar(p: &Plan) -> String {
    let u = Unidades::del_sistema();
    let (si, no): (Vec<&ElementoPlan>, Vec<_>) =
        p.elementos.iter().partition(|e| e.motivo.is_none());
    let mut t = format!("Plan {}\n\n", p.id);
    for e in &si {
        let nube = if e.nube {
            "  (sincronizado: puede desaparecer en otros dispositivos)"
        } else {
            ""
        };
        let _ = writeln!(
            t,
            "{:>10}  {:<24} {}{nube}",
            u.escribir(e.recuperable),
            veredicto(e.veredicto),
            e.ruta
        );
    }
    if !no.is_empty() {
        t.push_str("\nSe quedan donde están:\n");
        for e in &no {
            let m = e
                .motivo
                .map_or_else(String::new, |m| con_detalle(m, e.detalle.as_ref()));
            let _ = writeln!(t, "  {}: {m}", e.ruta);
            if let Some(h) = &e.herramienta {
                let _ = writeln!(t, "    {h}");
            }
        }
    }
    if si.is_empty() {
        t.push_str("\nNo hay nada que mover.\n");
        if p.elementos.iter().any(|e| e.motivo == Some(M::SinPapelera)) {
            let _ = writeln!(
                t,
                "Lo que no va a la papelera se puede borrar para siempre: diskspace apply {} --definitivo --confirmar",
                p.id
            );
        }
        return t;
    }
    let hasta = if si.iter().any(|e| e.recuperable_es_maximo) {
        "hasta "
    } else {
        ""
    };
    let _ = writeln!(
        t,
        "\nSimulación: no se ha cambiado nada.\nIrían a la papelera {hasta}{}. El espacio se libera al vaciarla.",
        u.escribir(si.iter().map(|e| e.recuperable).sum())
    );
    if p.instantaneas {
        t.push_str("Si hay instantáneas del sistema, el espacio puede tardar en volver.\n");
    }
    let _ = writeln!(t, "Para hacerlo: diskspace apply {} --confirmar", p.id);
    t
}

/// 0 si se hizo todo, 1 si algo se quedó sin hacer.
fn resultado(o: &[Operacion], json: bool, bien: impl Fn(E) -> bool) -> ExitCode {
    if json {
        como_json("operaciones", &o);
    } else {
        escribir(&o.iter().map(contar).collect::<String>());
    }
    if o.iter().flat_map(|o| &o.elementos).all(|e| bien(e.estado)) {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}

fn contar(o: &Operacion) -> String {
    let u = Unidades::del_sistema();
    let mut t = format!("Operación {}\n", o.id);
    for e in &o.elementos {
        let _ = write!(
            t,
            "{:>10}  {:<22} {}",
            u.escribir(e.en_disco),
            estado(e.estado),
            e.ruta
        );
        if let Some(m) = e.motivo {
            let _ = write!(t, ": {}", con_detalle(m, e.detalle.as_ref()));
        } else if let Some(d) = &e.detalle {
            let _ = write!(t, " → {d}");
        }
        t.push('\n');
    }
    if o.en_papelera > 0 {
        let _ = writeln!(
            t,
            "Movido a la papelera: {}. Se liberará al vaciarla.",
            u.escribir(o.en_papelera)
        );
    }
    if o.borrado > 0 {
        let _ = writeln!(t, "Borrado para siempre: {}", u.escribir(o.borrado));
    }
    t.push('\n');
    t
}

pub(crate) fn aplicar(
    id: u32,
    confirmar: bool,
    definitivo: bool,
    personales: bool,
    json: bool,
) -> ExitCode {
    let s = Arc::new(Sesion::nueva());
    abrir(&s);
    let p = match s.plan(id) {
        Ok(p) => p,
        Err(r) => return rechazado(&r),
    };
    if !confirmar {
        if json {
            como_json("plan", &p);
        } else {
            escribir(&mostrar(&p));
        }
        return ExitCode::SUCCESS;
    }
    let (modo, fin) = if definitivo {
        (ModoLimpieza::Definitivo, E::Borrado)
    } else {
        (ModoLimpieza::Papelera, E::EnPapelera)
    };
    detener_con_ctrl_c(&s);
    let ids: Vec<u32> = p.elementos.iter().map(|e| e.id).collect();
    match s.ejecutar(id, modo, &ids, personales, &mut |_| {}) {
        Ok(o) => resultado(&[o], json, |e| e == fin),
        Err(r) => rechazado(&r),
    }
}

pub(crate) fn historial(json: bool, copia: Option<Copia>) -> ExitCode {
    let s = Sesion::nueva();
    abrir(&s);
    if let Some(c) = copia {
        let f = match c {
            Copia::Json => Formato::Json,
            Copia::Csv => Formato::Csv,
        };
        return match s.exportar(f) {
            Ok(r) => {
                escribir(&format!("{r}\n"));
                ExitCode::SUCCESS
            }
            Err(r) => rechazado(&r),
        };
    }
    match s.historial() {
        Ok(h) if json => como_json("operaciones", &h),
        Ok(h) if h.is_empty() => escribir("Aún no se ha retirado nada.\n"),
        Ok(h) => escribir(&h.iter().map(contar).collect::<String>()),
        Err(r) => return rechazado(&r),
    }
    ExitCode::SUCCESS
}

/// Los elementos de una operación que siguen en la papelera.
fn en_papelera(s: &Sesion, id: u32) -> Result<Vec<u32>, ExitCode> {
    let h = s.historial().map_err(|r| rechazado(&r))?;
    let o = h
        .iter()
        .find(|o| o.id == id)
        .ok_or_else(|| fallo(&format!("No hay ninguna operación {id}.")))?;
    let v: Vec<u32> = o
        .elementos
        .iter()
        .filter(|e| e.restaurable)
        .map(|e| e.id)
        .collect();
    if v.is_empty() {
        return Err(fallo("Esa operación ya no tiene nada en la papelera."));
    }
    Ok(v)
}

pub(crate) fn restaurar(id: u32, otro_nombre: bool, json: bool) -> ExitCode {
    let s = Arc::new(Sesion::nueva());
    abrir(&s);
    let ids = match en_papelera(&s, id) {
        Ok(v) => v,
        Err(c) => return c,
    };
    detener_con_ctrl_c(&s);
    match s.restaurar(&ids, otro_nombre, &mut |_| {}) {
        Ok(o) => {
            let c = resultado(&o, json, |e| e != E::EnPapelera && e != E::Perdido);
            if !json
                && o.iter()
                    .flat_map(|o| &o.elementos)
                    .any(|e| e.motivo == Some(M::DestinoOcupado))
            {
                escribir(&format!(
                    "Para usar otro nombre: diskspace restaurar {id} --otro-nombre\n"
                ));
            }
            c
        }
        Err(r) => rechazado(&r),
    }
}

pub(crate) fn vaciar(id: u32, confirmar: bool, json: bool) -> ExitCode {
    let s = Arc::new(Sesion::nueva());
    abrir(&s);
    let ids = match en_papelera(&s, id) {
        Ok(v) => v,
        Err(c) => return c,
    };
    if !confirmar {
        escribir(&format!(
            "Simulación: se borrarían para siempre {} elementos. No se podrían restaurar.\nPara hacerlo: diskspace vaciar {id} --confirmar\n",
            ids.len()
        ));
        return ExitCode::SUCCESS;
    }
    detener_con_ctrl_c(&s);
    match s.vaciar(&ids, &mut |_| {}) {
        Ok(o) => resultado(&o, json, |e| e != E::EnPapelera && e != E::AMedias),
        Err(r) => rechazado(&r),
    }
}
