//! Evidencias que hay que buscar en el sistema: quién usa, quién instaló y
//! quién menciona cada cosa. Solo lee y no ejecuta ningún programa.

mod git;
mod paquetes;
mod referencias;

use diskspace_classify::{Comprobador, Consultado, Contexto, Senal, So};
use diskspace_core::{
    EstadoEvidencia as E, Evidencia, TipoEvidencia as T, Veredicto, nombre_visible, ruta_visible,
};
use diskspace_platform::{Procesos, Quien, Uso, equipo};
use diskspace_scan::{Arbol, Indice, marca};
pub use git::estado as estado_git;
use referencias::Referencia;
use std::path::{Path, PathBuf};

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

/// Con más archivos, la ficha dice que no lo sabe en vez de hacer esperar.
const EN_FICHA: usize = 500;

/// Preguntar quién tiene algo abierto cuesta en Windows milisegundos por archivo:
/// minutos en un disco entero. Al analizar solo se pregunta por lo que se va a
/// proponer; por lo demás, al abrir su ficha y siempre antes de retirarlo.
fn al_analizar(u: &Consultado<'_>) -> bool {
    u.regla
        .is_some_and(|r| r.blockers.open_handles && r.base_verdict == Veredicto::Listo)
}

/// Solo se niega si el sistema asegura que no está.
fn existe(r: &Path) -> bool {
    !matches!(r.symlink_metadata(), Err(e) if e.kind() == std::io::ErrorKind::NotFound)
}

/// Los archivos de un nodo, o `None` si son más de `maximo`.
fn archivos(a: &Arbol, nodo: Indice, maximo: usize) -> Option<Vec<PathBuf>> {
    let mut l = Vec::new();
    let mut pendientes = vec![nodo];
    while let Some(i) = pendientes.pop() {
        if a.ver(i).es(marca::CARPETA) {
            pendientes.extend(a.hijos(i).map(|h| h.indice));
        } else {
            l.push(a.ruta(i));
        }
        if l.len() > maximo {
            return None;
        }
    }
    Some(l)
}

/// Programas que tienen abierto un nodo o algo de dentro.
#[must_use]
pub fn quienes(p: &Procesos, a: &Arbol, nodo: Indice) -> Vec<Quien> {
    p.quienes(&a.ruta(nodo), &|max| archivos(a, nodo, max))
}

impl Comprobador for Sistema {
    fn comprobar(&self, u: &Consultado<'_>) -> Vec<Evidencia> {
        let mut v = Vec::with_capacity(3);
        if al_analizar(u) {
            v.push(self.abierto(u, usize::MAX));
        }
        v.push(self.referencia(u));
        if let Some((r, n)) = self.instalados(u).next() {
            let (n, r) = (nombre_visible(n.as_ref()), ruta_visible(r));
            v.push(Evidencia::nueva(T::Propietario, E::EnContra).con(
                format!("{n} está instalado en {r}."),
                format!("{n} is installed in {r}."),
            ));
        }
        v
    }

    fn localizar(&self, u: &Consultado<'_>) -> Option<Vec<Senal>> {
        // Un acceso directo a una carpeta solo la abre: no depende de lo que tiene.
        let solo_abre = |r: &Referencia| {
            r.origen
                .extension()
                .is_some_and(|x| x.eq_ignore_ascii_case("lnk"))
                && r.destino.is_dir()
        };
        let menciones = self.menciones(u).map(|r| Senal {
            ruta: r.destino.clone(),
            hereda: !solo_abre(r),
        });
        let instalados = self.instalados(u).map(|i| Senal {
            ruta: i.0.clone(),
            hereda: true,
        });
        Some(menciones.chain(instalados).collect())
    }

    fn detallar(&self, u: &Consultado<'_>) -> Vec<Evidencia> {
        let mut v = Vec::new();
        if !al_analizar(u) && u.regla.is_none_or(|r| r.blockers.open_handles) {
            v.push(self.abierto(u, EN_FICHA));
        }
        v.extend(git::evidencia(&u.ruta));
        v.extend(paquetes::dueno(&u.ruta));
        v
    }
}

impl Sistema {
    fn abierto(&self, u: &Consultado<'_>, tope: usize) -> Evidencia {
        match self
            .procesos
            .usa(&u.ruta, &|max| archivos(u.arbol, u.nodo, max.min(tope)))
        {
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

    /// Quién menciona esto o algo de dentro. Lo que ya no existe no cuenta: un acceso
    /// directo roto no puede romperse más.
    fn menciones<'a>(&'a self, u: &'a Consultado<'_>) -> impl Iterator<Item = &'a Referencia> {
        let i = self
            .referencias
            .partition_point(|r| r.destino.as_path() < u.ruta.as_path());
        self.referencias[i..]
            .iter()
            .take_while(|r| r.destino.starts_with(&u.ruta))
            .filter(|r| !r.origen.starts_with(&u.ruta) && existe(&r.destino))
    }

    /// Programas instalados aquí, o que contienen esto.
    fn instalados<'a>(
        &'a self,
        u: &'a Consultado<'_>,
    ) -> impl Iterator<Item = &'a (PathBuf, String)> {
        self.instalados
            .iter()
            .filter(|i| u.ruta.starts_with(&i.0) || (i.0.starts_with(&u.ruta) && existe(&i.0)))
    }

    fn referencia(&self, u: &Consultado<'_>) -> Evidencia {
        match self.menciones(u).next() {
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

    /// Lo que nadie menciona no hereda el bloqueo de su vecino; lo roto no cuenta;
    /// y la persona puede quitar el bloqueo, salvo que esté abierto.
    #[cfg(not(target_os = "macos"))]
    #[test]
    fn una_mencion_solo_bloquea_lo_que_menciona() {
        use diskspace_scan::Indice;
        let c = Caja::nueva().unwrap();
        let video = c.archivo("cosas/videos/a.mp4", 5000).unwrap();
        let usada = c.archivo("cosas/programa/app.bin", 5000).unwrap();
        let dentro = usada.parent().unwrap().canonicalize().unwrap();
        let ficticio = |destino: PathBuf| Referencia {
            destino,
            origen: PathBuf::from("acceso"),
        };
        let ver = |referencias: Vec<Referencia>, liberado: Option<&str>| {
            let a = analizar(
                c.ruta(),
                &Opciones::default(),
                &Control::default(),
                &mut |_, _| {},
            )
            .unwrap()
            .arbol;
            let ctx = Contexto::habitual(So::actual(), "/nadie");
            let s = Sistema {
                procesos: Procesos::tomar(),
                referencias,
                instalados: Vec::new(),
            };
            let nodo = |r: &str| a.buscar(&a.raiz().join(r)).unwrap();
            let l: Vec<Indice> = liberado.iter().map(|r| nodo(r)).collect();
            let m = Modelo::con_liberados(&a, &ctx, &CATALOGO, &s, 4_000_000_000, false, &l);
            [
                "cosas",
                "cosas/videos",
                "cosas/programa",
                "cosas/programa/app.bin",
            ]
            .map(|r| {
                let capa = m.de_nodo(&a, &ctx, nodo(r)).unwrap();
                let f = m.ficha(&a, &ctx, &CATALOGO, &s, capa.id).unwrap();
                assert!(capa.veredicto <= f.veredicto, "{r}: la ficha solo empeora");
                f.veredicto
            })
        };
        use Veredicto::{DecideTu as D, EnUso as U};
        assert_eq!(ver(vec![ficticio(dentro.clone())], None), [U, D, U, U]);
        let roto = dentro.with_file_name("ya-no-esta").join("x.exe");
        assert_eq!(ver(vec![ficticio(roto)], None), [D; 4]);
        let r = || vec![ficticio(dentro.clone())];
        assert_eq!(ver(r(), Some("cosas/programa")), [U, D, D, D]);
        assert_eq!(ver(r(), Some("cosas")), [D; 4]);
        // Lo abierto no se desbloquea: hay que cerrarlo.
        let hijo = diskspace_pruebas::mantener_abierto(&video).unwrap();
        let v = ver(r(), Some("cosas"));
        drop(hijo);
        assert_eq!((v[0], v[1]), (U, U));
    }
}
