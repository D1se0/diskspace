//! Evidencias que hay que buscar en el sistema: quién usa, quién instaló y
//! quién menciona cada cosa. Solo lee y no ejecuta ningún programa.

mod git;
mod paquetes;
mod referencias;

use diskspace_classify::{Comprobador, Consultado, Contexto, So};
use diskspace_core::{
    EstadoEvidencia as E, Evidencia, TipoEvidencia as T, nombre_visible, ruta_visible,
};
use diskspace_platform::{Procesos, Uso, equipo};
use diskspace_scan::{Arbol, marca};
pub use git::estado as estado_git;
use referencias::Referencia;
use std::path::PathBuf;

/// Contexto de este equipo, con las carpetas donde el usuario las tenga.
#[must_use]
pub fn contexto() -> Contexto {
    let casa = equipo::personal().unwrap_or_default();
    let mut c = Contexto::habitual(So::actual(), &casa.to_string_lossy());
    for (n, r) in equipo::conocidas() {
        c.fijar(n, &r);
    }
    c.nubes.extend(
        equipo::sincronizadas()
            .iter()
            .map(|r| c.so.partes(&r.to_string_lossy())),
    );
    c
}

/// Foto del sistema en un momento dado.
#[derive(Debug)]
pub struct Sistema {
    procesos: Procesos,
    referencias: Vec<Referencia>,
    instalados: Vec<(PathBuf, String)>,
}

impl Sistema {
    /// Reúne lo que se consulta una sola vez por análisis.
    #[must_use]
    pub fn tomar(a: &Arbol) -> Self {
        let casa = equipo::personal();
        let mut referencias = referencias::del_sistema(casa.as_deref());
        referencias.extend(referencias::enlaces(a));
        referencias.sort_by(|x, y| x.destino.cmp(&y.destino));
        Self {
            procesos: Procesos::tomar(),
            referencias,
            instalados: paquetes::instalados(),
        }
    }
}

impl Comprobador for Sistema {
    fn comprobar(&self, u: &Consultado<'_>) -> Vec<Evidencia> {
        let mut v = Vec::with_capacity(3);
        // Sin regla no hay nada que proponer: basta con mirarlo al abrir la ficha.
        if u.regla.is_some_and(|r| r.blockers.open_handles) {
            v.push(self.abierto(u));
        }
        v.push(self.referencia(u));
        let instalado = self
            .instalados
            .iter()
            .find(|i| i.0.starts_with(&u.ruta) || u.ruta.starts_with(&i.0));
        if let Some((r, n)) = instalado {
            let (n, r) = (nombre_visible(n.as_ref()), ruta_visible(r));
            v.push(Evidencia::nueva(T::Propietario, E::EnContra).con(
                format!("{n} está instalado en {r}."),
                format!("{n} is installed in {r}."),
            ));
        }
        v
    }

    fn detallar(&self, u: &Consultado<'_>) -> Vec<Evidencia> {
        let mut v = Vec::new();
        if u.regla.is_none() {
            v.push(self.abierto(u));
        }
        v.extend(git::evidencia(&u.ruta));
        v.extend(paquetes::dueno(&u.ruta));
        v
    }
}

impl Sistema {
    fn abierto(&self, u: &Consultado<'_>) -> Evidencia {
        let archivos = |maximo: usize| {
            let mut l = Vec::new();
            let mut pendientes = vec![u.nodo];
            while let Some(i) = pendientes.pop() {
                if u.arbol.ver(i).es(marca::CARPETA) {
                    pendientes.extend(u.arbol.hijos(i).map(|h| h.indice));
                } else {
                    l.push(u.arbol.ruta(i));
                }
                if l.len() > maximo {
                    return None;
                }
            }
            Some(l)
        };
        match self.procesos.usa(&u.ruta, &archivos) {
            Uso::Abierto(n) if n.is_empty() => Evidencia::nueva(T::Abierto, E::EnContra),
            Uso::Abierto(n) => {
                let n = nombre_visible(n.as_ref());
                Evidencia::nueva(T::Abierto, E::EnContra)
                    .con(format!("Lo usa «{n}»."), format!("“{n}” is using it."))
            }
            Uso::Libre { sin_mirar: 0 } => Evidencia::nueva(T::Abierto, E::AFavor),
            Uso::Libre { sin_mirar: n } => Evidencia::nueva(T::Abierto, E::AFavor).con(
                format!("{n} procesos de otros usuarios o del sistema no se dejan consultar."),
                format!("{n} processes from other users or the system cannot be inspected."),
            ),
            Uso::NoSe => Evidencia::nueva(T::Abierto, E::NoComprobable),
        }
    }

    fn referencia(&self, u: &Consultado<'_>) -> Evidencia {
        let i = self
            .referencias
            .partition_point(|r| r.destino.as_path() < u.ruta.as_path());
        let hallada = self.referencias[i..]
            .iter()
            .take_while(|r| r.destino.starts_with(&u.ruta))
            .find(|r| !r.origen.starts_with(&u.ruta));
        match hallada {
            Some(r) => {
                let o = ruta_visible(&r.origen);
                Evidencia::nueva(T::Referencia, E::EnContra)
                    .con(format!("Lo menciona {o}."), format!("Mentioned by {o}."))
            }
            None => Evidencia::nueva(T::Referencia, E::AFavor)
                .con(referencias::MIRADO.0, referencias::MIRADO.1),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use diskspace_classify::{CATALOGO, Modelo};
    use diskspace_core::Veredicto;
    use diskspace_pruebas::Caja;
    use diskspace_scan::{Control, Opciones, analizar};

    /// Un archivo abierto y un enlace externo frenan una caché que, sin ellos,
    /// estaría lista.
    #[test]
    fn lo_abierto_y_lo_enlazado_no_se_proponen() {
        let c = Caja::nueva().unwrap();
        let cache = if cfg!(windows) {
            "ana/AppData/Local/pip/Cache"
        } else if cfg!(target_os = "macos") {
            "ana/Library/Caches/pip"
        } else {
            "ana/.cache/pip"
        };
        let f = c.archivo(format!("{cache}/a.whl"), 5000).unwrap();
        c.carpeta("ana/otra").unwrap();
        let ver = |sistema_abierto: bool| {
            let a = analizar(
                c.ruta(),
                &Opciones::default(),
                &Control::default(),
                &mut |_, _| {},
            )
            .unwrap();
            let ctx =
                Contexto::habitual(So::actual(), &a.arbol.raiz().join("ana").to_string_lossy());
            let s = Sistema::tomar(&a.arbol);
            // Lejos en el futuro, para que no cuente como reciente.
            let m = Modelo::nuevo(&a.arbol, &ctx, &CATALOGO, &s, 4_000_000_000, false);
            let i = a.arbol.buscar(&a.arbol.raiz().join(cache)).unwrap();
            let capa = m.de_nodo(&a.arbol, &ctx, i).unwrap();
            let ficha = m.ficha(&a.arbol, &ctx, &CATALOGO, &s, capa.id).unwrap();
            let e = ficha
                .evidencias
                .into_iter()
                .find(|e| {
                    e.tipo
                        == if sistema_abierto {
                            T::Abierto
                        } else {
                            T::Referencia
                        }
                })
                .unwrap();
            (capa.veredicto, e)
        };
        if cfg!(target_os = "macos") {
            assert_eq!(
                ver(true).0,
                Veredicto::Regenerable,
                "sin comprobar procesos nada está listo"
            );
            return;
        }
        assert_eq!(ver(true).0, Veredicto::Listo);
        {
            let hijo = diskspace_pruebas::mantener_abierto(&f).unwrap();
            let (v, e) = ver(true);
            drop(hijo);
            assert_eq!((v, e.estado), (Veredicto::EnUso, E::EnContra));
            let quien = e.detalle.unwrap().es.to_lowercase();
            assert!(quien.contains("sleep") || quien.contains("ping"), "{quien}");
        }
        assert_eq!(ver(true).0, Veredicto::Listo);
        if c.enlace_simbolico(f.parent().unwrap(), "ana/otra/enlace")
            .is_ok()
        {
            let (v, e) = ver(false);
            assert_eq!((v, e.estado), (Veredicto::EnUso, E::EnContra));
            assert!(e.detalle.unwrap().es.contains("enlace"));
        }
    }
}
