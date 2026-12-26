//! Fallos provocados. Todo ocurre dentro de una carpeta temporal propia; en
//! Linux, también la papelera.

use crate::*;
use diskspace_classify::{Contexto, So};
use diskspace_core::{
    EstadoElemento as E, ModoLimpieza as Modo, MotivoLimpieza as M, Operacion, Textos, Veredicto,
};
use diskspace_pruebas::Caja;
use proptest::prelude::*;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, PoisonError, RwLock};

/// Un proceso recién lanzado comparte un instante los archivos que otra prueba
/// tenga abiertos. Lanzar y escribir se turnan.
static TURNO: RwLock<()> = RwLock::new(());

fn escribir(p: &Path, texto: &str) {
    let _t = TURNO.read().unwrap_or_else(PoisonError::into_inner);
    fs::write(p, texto).unwrap();
}

fn lanzar<T>(f: impl FnOnce() -> T) -> T {
    let _t = TURNO.write().unwrap_or_else(PoisonError::into_inner);
    f()
}

#[path = "pruebas_copias.rs"]
mod copias;

struct Banco {
    caja: Caja,
    casa: PathBuf,
}

type Gancho = Box<dyn Fn(Paso) + Send + Sync>;

fn contexto(casa: &Path) -> Contexto {
    Contexto::habitual(So::actual(), &casa.to_string_lossy())
}

fn papelera(raiz: &Path) -> Box<dyn Papelera> {
    #[cfg(target_os = "linux")]
    return papelera_en(&raiz.join("Papelera"));
    #[cfg(not(target_os = "linux"))]
    return papelera_del_sistema(&contexto(raiz));
}

fn abrir(raiz: &Path, g: Gancho) -> (Taller, diskspace_core::EstadoRegistro) {
    let c = contexto(&raiz.join("ana"));
    Taller::con(&raiz.join("datos"), c, papelera(raiz), g).unwrap()
}

fn candidato(ruta: &Path, veredicto: Veredicto) -> Candidato {
    let t = |s: &str| Textos {
        es: s.into(),
        en: s.into(),
    };
    Candidato {
        ruta: ruta.into(),
        nombre: t(&ruta.file_name().unwrap().to_string_lossy()),
        veredicto,
        evidencias: vec![],
        categoria: diskspace_core::Categoria::Desconocido,
        si_se_borra: t(""),
        recuperar: t(""),
        herramienta: None,
        es_maximo: false,
        testigos: vec![],
    }
}

fn nada(_: diskspace_core::AvanceOperacion) {}
static NO: AtomicBool = AtomicBool::new(false);

impl Banco {
    fn nuevo() -> Self {
        let caja = Caja::nueva().unwrap();
        caja.carpeta("ana").unwrap();
        let casa = caja.ruta().canonicalize().unwrap().join("ana");
        Self { caja, casa }
    }
    fn raiz(&self) -> &Path {
        self.casa.parent().unwrap()
    }
    fn taller(&self) -> Taller {
        abrir(self.raiz(), Box::new(|_| ())).0
    }
    fn con(&self, g: impl Fn(Paso) + Send + Sync + 'static) -> Taller {
        abrir(self.raiz(), Box::new(g)).0
    }
    fn archivo(&self, r: &str, texto: &str) -> PathBuf {
        let p = self.casa.join(r);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        escribir(&p, texto);
        p
    }
    /// Planifica y ejecuta. Entre medias llama a `antes`.
    fn hacer(&self, t: &mut Taller, r: &[&Path], modo: Modo, antes: impl FnOnce()) -> Operacion {
        let c = r.iter().map(|p| candidato(p, Veredicto::Listo)).collect();
        let plan = t.planificar(c).unwrap();
        antes();
        let ids: Vec<u32> = plan.elementos.iter().map(|e| e.id).collect();
        t.ejecutar(plan.id, modo, &ids, &NO, &mut nada).unwrap()
    }
}

impl Drop for Banco {
    /// En Windows y macOS la papelera es la del equipo: se quita solo lo de esta prueba.
    fn drop(&mut self) {
        if cfg!(not(target_os = "linux")) && !std::thread::panicking() {
            let mut t = self.taller();
            let ids: Vec<u32> = t
                .historial()
                .unwrap()
                .iter()
                .flat_map(|o| &o.elementos)
                .filter(|e| e.restaurable)
                .map(|e| e.id)
                .collect();
            t.vaciar(&ids, &NO, &mut nada).unwrap();
        }
    }
}

type Foto = BTreeMap<PathBuf, (Option<Vec<u8>>, u64)>;

/// Todo lo que hay bajo una carpeta: ruta relativa, contenido, fecha y permisos.
fn foto(p: &Path) -> Foto {
    fn ir(base: &Path, p: &Path, v: &mut Foto) {
        let m = p.symlink_metadata().unwrap();
        #[cfg(unix)]
        let modo = {
            use std::os::unix::fs::MetadataExt;
            u64::from(m.mode())
        };
        #[cfg(windows)]
        let modo = u64::from(m.permissions().readonly());
        let datos = if m.is_symlink() {
            Some(
                fs::read_link(p)
                    .unwrap()
                    .into_os_string()
                    .into_encoded_bytes(),
            )
        } else if m.is_file() {
            let mut d = fs::read(p).unwrap();
            let f = m.modified().unwrap();
            d.extend(format!("{f:?}").bytes());
            Some(d)
        } else {
            None
        };
        v.insert(p.strip_prefix(base).unwrap().into(), (datos, modo));
        if m.is_dir() {
            for e in fs::read_dir(p).unwrap() {
                ir(base, &e.unwrap().path(), v);
            }
        }
    }
    let _t = TURNO.read().unwrap_or_else(PoisonError::into_inner);
    let mut v = BTreeMap::new();
    ir(p, p, &mut v);
    v
}

#[test]
fn a_la_papelera_y_de_vuelta() {
    let b = Banco::nuevo();
    let f = b.archivo("cache/a/uno.txt", "uno");
    b.archivo("cache/dos.txt", "dos");
    let dir = b.casa.join("cache");
    let antes = foto(&b.casa);
    let mut t = b.taller();
    let o = b.hacer(&mut t, &[&dir], Modo::Papelera, || {});
    let e = &o.elementos[0];
    assert_eq!(
        (e.estado, e.archivos, e.restaurable),
        (E::EnPapelera, 2, true)
    );
    assert!(!f.exists() && !dir.exists());
    assert!(o.en_papelera > 0 && o.borrado == 0, "mover no es liberar");
    // El historial se conserva al volver a abrir.
    drop(t);
    let mut t = b.taller();
    assert_eq!(t.historial().unwrap(), std::slice::from_ref(&o));
    let r = t.restaurar(&[e.id], false, &NO, &mut nada).unwrap();
    assert_eq!(r[0].elementos[0].estado, E::Restaurado);
    assert_eq!(foto(&b.casa), antes);
    #[cfg(target_os = "linux")]
    for d in ["info", "files"] {
        let n = fs::read_dir(b.raiz().join("Papelera").join(d))
            .unwrap()
            .count();
        assert_eq!(n, 0, "la papelera queda como estaba");
    }
    // Restaurar o vaciar dos veces no hace nada.
    t.restaurar(&[e.id], true, &NO, &mut nada).unwrap();
    t.vaciar(&[e.id], &NO, &mut nada).unwrap();
    assert_eq!(foto(&b.casa), antes);
}

#[test]
fn restaurar_nunca_sobrescribe() {
    let b = Banco::nuevo();
    let f = b.archivo("x/foto.jpg", "original");
    let mut t = b.taller();
    let o = b.hacer(&mut t, &[&f], Modo::Papelera, || {});
    let id = o.elementos[0].id;
    b.archivo("x/foto.jpg", "otra");
    let r = t.restaurar(&[id], false, &NO, &mut nada).unwrap();
    let e = &r[0].elementos[0];
    assert_eq!(
        (e.estado, e.motivo, e.restaurable),
        (E::EnPapelera, Some(M::DestinoOcupado), true)
    );
    let r = t.restaurar(&[id], true, &NO, &mut nada).unwrap();
    let e = &r[0].elementos[0];
    assert_eq!(e.estado, E::Restaurado);
    assert!(
        e.detalle
            .as_ref()
            .unwrap()
            .contains("foto (restaurado).jpg")
    );
    assert_eq!(fs::read_to_string(&f).unwrap(), "otra");
    assert_eq!(
        fs::read_to_string(f.with_file_name("foto (restaurado).jpg")).unwrap(),
        "original"
    );
    // Si su carpeta ya no existe, se crea de nuevo.
    let g = b.archivo("y/z/nota", "n");
    let o = b.hacer(&mut t, &[&g], Modo::Papelera, || {});
    fs::remove_dir_all(b.casa.join("y")).unwrap();
    t.restaurar(&[o.elementos[0].id], false, &NO, &mut nada)
        .unwrap();
    assert_eq!(fs::read_to_string(&g).unwrap(), "n");
}

/// Cada cambio entre la revisión y la acción hace que el elemento se omita.
#[test]
fn lo_que_cambia_se_omite() {
    type Cambio = (&'static str, fn(&Path), M);
    let cambios: &[Cambio] = &[
        (
            "contenido del mismo tamaño",
            |d| fs::write(d.join("a"), "UNO").unwrap(),
            M::Cambiado,
        ),
        (
            "archivo nuevo dentro",
            |d| fs::write(d.join("nuevo"), "n").unwrap(),
            M::Cambiado,
        ),
        (
            "archivo de menos",
            |d| fs::remove_file(d.join("a")).unwrap(),
            M::Cambiado,
        ),
        (
            "movido a otra subcarpeta",
            |d| fs::rename(d.join("a"), d.join("sub/a")).unwrap(),
            M::Cambiado,
        ),
        (
            "sustituido por otra carpeta",
            |d| {
                fs::rename(d, d.with_file_name("vieja")).unwrap();
                fs::create_dir(d).unwrap();
            },
            M::Cambiado,
        ),
        (
            "borrado",
            |d| fs::remove_dir_all(d).unwrap(),
            M::Desaparecido,
        ),
        (
            "algo protegido dentro",
            |d| fs::create_dir(d.join(".git")).unwrap(),
            M::Protegido,
        ),
    ];
    for modo in [Modo::Papelera, Modo::Definitivo] {
        for (que, cambio, motivo) in cambios {
            let b = Banco::nuevo();
            b.archivo("d/a", "uno");
            b.archivo("d/sub/b", "dos");
            let d = b.casa.join("d");
            let mut t = b.taller();
            let mut despues = BTreeMap::new();
            let o = b.hacer(&mut t, &[&d], modo, || {
                cambio(&d);
                despues = foto(&b.casa);
            });
            let e = &o.elementos[0];
            assert_eq!((e.estado, e.motivo), (E::Omitido, Some(*motivo)), "{que}");
            assert_eq!(foto(&b.casa), despues, "{que}");
        }
    }
}

#[cfg(unix)]
#[test]
fn los_enlaces_puestos_a_ultima_hora_no_engañan() {
    let b = Banco::nuevo();
    let f = b.archivo("m/d/a", "uno");
    let valioso = b.archivo("valioso/d/a", "no tocar");
    let mut t = b.taller();
    let antes = foto(&b.casa.join("valioso"));
    // La carpeta de en medio pasa a ser un enlace a otra.
    let o = b.hacer(&mut t, &[f.parent().unwrap()], Modo::Definitivo, || {
        fs::rename(b.casa.join("m"), b.casa.join("m2")).unwrap();
        std::os::unix::fs::symlink(b.casa.join("valioso"), b.casa.join("m")).unwrap();
    });
    assert_eq!(o.elementos[0].motivo, Some(M::Cambiado));
    // El propio elemento pasa a ser un enlace.
    let g = b.archivo("n/a", "x");
    let o = b.hacer(&mut t, &[&g], Modo::Papelera, || {
        fs::remove_file(&g).unwrap();
        std::os::unix::fs::symlink(&valioso, &g).unwrap();
    });
    assert_eq!(o.elementos[0].motivo, Some(M::Enlace));
    // Un enlace no entra en un plan.
    let p = t.planificar(vec![candidato(&g, Veredicto::Listo)]).unwrap();
    assert_eq!(p.elementos[0].motivo, Some(M::Enlace));
    // Borrar una carpeta con enlaces dentro no sigue esos enlaces.
    std::os::unix::fs::symlink(b.casa.join("valioso"), b.casa.join("n/fuera")).unwrap();
    let o = b.hacer(&mut t, &[&b.casa.join("n")], Modo::Definitivo, || {});
    assert_eq!(o.elementos[0].estado, E::Borrado);
    assert_eq!(foto(&b.casa.join("valioso")), antes);
}

#[cfg(any(target_os = "linux", windows))]
#[test]
fn lo_abierto_se_omite() {
    let b = Banco::nuevo();
    let f = b.archivo("d/a", "uno");
    let mut t = b.taller();
    let hijo = std::sync::Mutex::new(None);
    let o = b.hacer(&mut t, &[f.parent().unwrap()], Modo::Papelera, || {
        *hijo.lock().unwrap() = Some(lanzar(|| diskspace_pruebas::mantener_abierto(&f)).unwrap());
    });
    assert_eq!(o.elementos[0].motivo, Some(M::EnUso));
    assert!(f.exists());
    let p = t.planificar(vec![candidato(&f, Veredicto::Listo)]).unwrap();
    assert_eq!(
        (p.elementos[0].motivo, p.elementos[0].veredicto),
        (Some(M::EnUso), Veredicto::EnUso)
    );
}

#[test]
fn un_plan_no_se_puede_forzar() {
    let b = Banco::nuevo();
    let clave = b.archivo("x/.ssh/id", "secreta");
    let bueno = b.archivo("y/bueno", "b");
    let usado = b.archivo("y/usado", "u");
    let otro = b.archivo("y/otro", "o");
    let mut t = b.taller();
    let p = t
        .planificar(vec![
            // La interfaz dice «listo», pero manda la lista de protección.
            candidato(&b.casa.join("x"), Veredicto::Listo),
            candidato(&b.casa, Veredicto::Listo),
            candidato(&b.raiz().join("datos"), Veredicto::Listo),
            candidato(&usado, Veredicto::EnUso),
            Candidato {
                herramienta: Some("apt-get clean".into()),
                ..candidato(&otro, Veredicto::Listo)
            },
            candidato(&bueno, Veredicto::Listo),
        ])
        .unwrap();
    let motivos: Vec<_> = p.elementos.iter().map(|e| e.motivo).collect();
    assert_eq!(motivos[0], None, "primero lo que sí se puede");
    assert_eq!(
        motivos.iter().filter(|m| **m == Some(M::Protegido)).count(),
        3
    );
    assert!(motivos.contains(&Some(M::EnUso)) && motivos.contains(&Some(M::Herramienta)));
    // Aunque se pidan todos, y otros inventados, solo se toca el admitido.
    let mut ids: Vec<u32> = p.elementos.iter().map(|e| e.id).collect();
    ids.extend([0, 9999]);
    let o = t
        .ejecutar(p.id, Modo::Definitivo, &ids, &NO, &mut nada)
        .unwrap();
    assert_eq!(
        o.elementos
            .iter()
            .filter(|e| e.estado == E::Borrado)
            .count(),
        1
    );
    assert!(clave.exists() && usado.exists() && otro.exists() && !bueno.exists());
    // Ni se repite, ni existe otro.
    for id in [p.id, 77] {
        assert!(t.plan(id).is_err());
        assert!(
            t.ejecutar(id, Modo::Papelera, &ids, &NO, &mut nada)
                .is_err()
        );
    }
}

#[test]
fn lo_personal_no_se_borra_en_grupo() {
    let b = Banco::nuevo();
    let (x, y) = (b.archivo("p/x", "x"), b.archivo("p/y", "y"));
    let mut t = b.taller();
    let v = |p: &Path| candidato(p, Veredicto::DecideTu);
    let p = t.planificar(vec![v(&x), v(&y)]).unwrap();
    let ids: Vec<u32> = p.elementos.iter().map(|e| e.id).collect();
    let o = t
        .ejecutar(p.id, Modo::Definitivo, &ids, &NO, &mut nada)
        .unwrap();
    assert!(
        o.elementos
            .iter()
            .all(|e| e.motivo == Some(M::PersonalEnGrupo))
    );
    assert!(x.exists() && y.exists());
    // Salvo que lo pida expresamente. Lo protegido sigue sin tocarse.
    let clave = b.archivo("p/z/.ssh/id", "clave");
    let z = b.archivo("p/w", "w");
    let p = t
        .planificar(vec![v(&y), v(&z), v(&b.casa.join("p/z"))])
        .unwrap();
    let ids: Vec<u32> = p.elementos.iter().map(|e| e.id).collect();
    let o = t
        .ejecutar_con(p.id, Modo::Definitivo, &ids, true, &NO, &mut nada)
        .unwrap();
    let borrados = o.elementos.iter().filter(|e| e.estado == E::Borrado);
    assert_eq!(borrados.count(), 2);
    assert!(!y.exists() && !z.exists() && clave.exists());
    let p = t.planificar(vec![v(&x)]).unwrap();
    let o = t
        .ejecutar(p.id, Modo::Definitivo, &[p.elementos[0].id], &NO, &mut nada)
        .unwrap();
    assert_eq!(o.elementos[0].estado, E::Borrado);
    assert!(!x.exists());
}

#[test]
fn se_puede_quitar_del_plan_y_detener() {
    let b = Banco::nuevo();
    let v: Vec<PathBuf> = (0..5).map(|i| b.archivo(&format!("p/{i}"), "x")).collect();
    let mut t = b.taller();
    let c = v.iter().map(|p| candidato(p, Veredicto::Listo)).collect();
    let p = t.planificar(c).unwrap();
    let ids: Vec<u32> = p.elementos[..4].iter().map(|e| e.id).collect();
    let parar = AtomicBool::new(false);
    let o = t
        .ejecutar(p.id, Modo::Papelera, &ids, &parar, &mut |a| {
            assert_eq!(a.total, 4);
            if a.hechos == 2 {
                parar.store(true, Ordering::Relaxed);
            }
        })
        .unwrap();
    assert!(o.cancelada);
    let estados: Vec<_> = o.elementos.iter().map(|e| (e.estado, e.motivo)).collect();
    let hecho = (E::EnPapelera, None);
    let no = (E::Omitido, Some(M::Cancelado));
    assert_eq!(estados, [hecho, hecho, no, no]);
    assert_eq!(v.iter().filter(|p| p.exists()).count(), 3);
}

/// Dos elegidos, uno dentro de otro, cuentan una vez.
#[test]
fn lo_contenido_no_se_cuenta_dos_veces() {
    let b = Banco::nuevo();
    let f = b.archivo("d/sub/a", "x");
    let vecino = b.archivo("d-otra/a", "x");
    let mut t = b.taller();
    let l = [&f, f.parent().unwrap(), &b.casa.join("d"), &vecino];
    let o = b.hacer(&mut t, &l, Modo::Papelera, || {});
    assert_eq!(o.elementos.len(), 2);
    assert!(o.elementos.iter().all(|e| e.estado == E::EnPapelera));
}

/// Lo que aparece mientras se borra no estaba en la revisión: se queda.
#[test]
fn el_borrado_definitivo_no_toca_lo_nuevo() {
    let b = Banco::nuevo();
    b.archivo("d/a", "a");
    b.archivo("d/sub/b", "b");
    let d = b.casa.join("d");
    let d2 = d.clone();
    let mut t = b.con(move |p| {
        if p == Paso::Registrado {
            fs::write(d2.join("sub/recien"), "nuevo").unwrap();
            fs::write(d2.join("a"), "cambiado").unwrap();
        }
    });
    let o = b.hacer(&mut t, &[&d], Modo::Definitivo, || {});
    assert_eq!(
        (o.elementos[0].estado, o.elementos[0].motivo),
        (E::AMedias, Some(M::Cambiado))
    );
    assert!(!d.join("sub/b").exists());
    assert_eq!(fs::read_to_string(d.join("sub/recien")).unwrap(), "nuevo");
    assert_eq!(fs::read_to_string(d.join("a")).unwrap(), "cambiado");
}

#[test]
fn vaciar_solo_quita_lo_que_envio_diskspace() {
    let b = Banco::nuevo();
    let (x, y) = (b.archivo("d/x", "x"), b.archivo("e/y", "y"));
    fs::hard_link(&y, b.casa.join("mismo-y")).unwrap();
    let mut t = b.taller();
    let o = b.hacer(&mut t, &[x.parent().unwrap(), &y], Modo::Papelera, || {});
    let ids: Vec<u32> = o.elementos.iter().map(|e| e.id).collect();
    #[cfg(target_os = "linux")]
    let ajeno = {
        let p = b.raiz().join("Papelera/files/ajeno");
        fs::write(&p, "de otro programa").unwrap();
        // Alguien cambia algo dentro de la papelera: ya no es lo que se envió.
        fs::write(b.raiz().join("Papelera/files/d/mas"), "más").unwrap();
        p
    };
    let r = t.vaciar(&ids, &NO, &mut nada).unwrap();
    assert!(r[0].medido.is_some());
    let de = |n: &str| {
        r[0].elementos
            .iter()
            .find(|e| e.nombre.es == n)
            .unwrap()
            .clone()
    };
    assert_eq!(de("y").estado, E::Borrado);
    assert_eq!(fs::read_to_string(b.casa.join("mismo-y")).unwrap(), "y");
    #[cfg(target_os = "linux")]
    {
        assert!(ajeno.exists());
        assert_eq!(
            (de("d").estado, de("d").motivo),
            (E::EnPapelera, Some(M::Cambiado))
        );
        assert!(b.raiz().join("Papelera/files/d/x").exists());
        assert!(!b.raiz().join("Papelera/info/y.trashinfo").exists());
    }
}

#[test]
fn dos_ventanas_no_trabajan_a_la_vez() {
    let b = Banco::nuevo();
    let f = b.archivo("d/a", "x");
    let g = b.archivo("d/b", "x");
    let mut t = b.taller();
    let p = t.planificar(vec![candidato(&f, Veredicto::Listo)]).unwrap();
    let ids = [p.elementos[0].id];
    let mut visto = false;
    t.ejecutar(p.id, Modo::Papelera, &ids, &NO, &mut |_| {
        let (mut otra, estado) = abrir(b.raiz(), Box::new(|_| ()));
        assert!(
            estado.reconciliadas.is_empty(),
            "no toca lo que hace la primera"
        );
        let q = otra
            .planificar(vec![candidato(&g, Veredicto::Listo)])
            .unwrap();
        let r = otra.ejecutar(q.id, Modo::Papelera, &[q.elementos[0].id], &NO, &mut nada);
        assert_eq!(r.unwrap_err().motivo, M::EnUso);
        visto = true;
    })
    .unwrap();
    assert!(visto && g.exists() && !f.exists());
}

/// Una papelera con tope: lo que no cabe se sabe antes de empezar.
#[test]
fn lo_que_no_cabe_en_la_papelera_se_avisa() {
    struct Pequena;
    impl Papelera for Pequena {
        fn disponible(&self, _: &Path) -> bool {
            true
        }
        fn hueco(&self, _: &Path) -> Option<u64> {
            Some(20_000)
        }
        fn enviar(
            &self,
            _: Objetivo<'_>,
            _: &mut dyn FnMut(&Lugar) -> Result<(), Fallo>,
            _: &dyn Fn(Paso),
        ) -> Result<Lugar, Fallo> {
            Err(M::SinPapelera.into())
        }
        fn buscar(&self, _: Objetivo<'_>) -> Option<Lugar> {
            None
        }
        fn describe(&self, _: &Path, _: &Path) -> bool {
            false
        }
    }
    let b = Banco::nuevo();
    let largo = "v".repeat(12_000);
    let v: Vec<_> = ["v/a", "v/b", "v/c"]
        .iter()
        .enumerate()
        .map(|(i, r)| b.archivo(r, if i < 2 { &largo } else { "poco" }))
        .collect();
    let (mut t, _) = Taller::con(
        &b.raiz().join("datos"),
        contexto(&b.casa),
        Box::new(Pequena),
        Box::new(|_| ()),
    )
    .unwrap();
    let p = t
        .planificar(
            v.iter()
                .map(|f| candidato(f, Veredicto::DecideTu))
                .collect(),
        )
        .unwrap();
    let motivos: Vec<_> = p.elementos.iter().map(|e| e.motivo).collect();
    // Cabe uno de los grandes y el pequeño; el otro grande ya no.
    assert_eq!(motivos, [None, None, Some(M::SinPapelera)]);
    let ids: Vec<u32> = p.elementos.iter().map(|e| e.id).collect();
    let o = t
        .ejecutar_con(p.id, Modo::Definitivo, &ids, true, &NO, &mut nada)
        .unwrap();
    assert!(o.elementos.iter().all(|e| e.estado == E::Borrado));
    assert!(v.iter().all(|f| !f.exists()));
}

/// Una papelera que no puede: nada se borra por su cuenta.
#[test]
fn sin_papelera_se_detiene_y_pregunta() {
    struct Ninguna;
    impl Papelera for Ninguna {
        fn disponible(&self, _: &Path) -> bool {
            false
        }
        fn enviar(
            &self,
            _: Objetivo<'_>,
            _: &mut dyn FnMut(&Lugar) -> Result<(), Fallo>,
            _: &dyn Fn(Paso),
        ) -> Result<Lugar, Fallo> {
            Err(M::SinPapelera.into())
        }
        fn buscar(&self, _: Objetivo<'_>) -> Option<Lugar> {
            None
        }
        fn describe(&self, _: &Path, _: &Path) -> bool {
            false
        }
    }
    let b = Banco::nuevo();
    let f = b.archivo("d/a", "x");
    let c = contexto(&b.casa);
    let (mut t, _) = Taller::con(
        &b.raiz().join("datos"),
        c,
        Box::new(Ninguna),
        Box::new(|_| ()),
    )
    .unwrap();
    let o = b.hacer(&mut t, &[&f], Modo::Papelera, || {});
    assert_eq!(o.elementos[0].motivo, Some(M::SinPapelera));
    assert!(f.exists());
    // Solo si la persona pide el borrado definitivo.
    let o = b.hacer(&mut t, &[&f], Modo::Definitivo, || {});
    assert_eq!(o.elementos[0].estado, E::Borrado);
}

#[test]
fn el_historial_se_exporta_sin_pisar_nada() {
    let b = Banco::nuevo();
    let f = b.archivo(
        "d/=1+1,\"x\""
            .replace('"', if cfg!(windows) { "'" } else { "\"" })
            .as_str(),
        "x",
    );
    let mut t = b.taller();
    b.hacer(&mut t, &[&f], Modo::Papelera, || {});
    let d = b.caja.carpeta("salida").unwrap();
    let uno = t.exportar(&d, Formato::Csv).unwrap();
    let dos = t.exportar(&d, Formato::Csv).unwrap();
    assert_ne!(uno, dos);
    let csv = fs::read_to_string(uno).unwrap();
    assert!(
        csv.contains("en-papelera") && csv.contains("\"'=1+1,"),
        "{csv}"
    );
    let j = fs::read_to_string(t.exportar(&d, Formato::Json).unwrap()).unwrap();
    let j: serde_json::Value = serde_json::from_str(&j).unwrap();
    assert_eq!(j["operaciones"][0]["elementos"][0]["estado"], "en-papelera");
}

/// Otro programa cambia el archivo sin parar mientras se retira. Pase lo que
/// pase, no se pierde ninguna de las versiones que no se revisaron.
#[cfg(target_os = "linux")]
#[test]
fn en_plena_carrera_no_se_pierde_nada() {
    let b = Banco::nuevo();
    let f = b.archivo("d/a", "revisado");
    let mut t = b.taller();
    for i in 0..60 {
        fs::write(&f, "revisado").unwrap();
        let p = t.planificar(vec![candidato(&f, Veredicto::Listo)]).unwrap();
        let listo = AtomicBool::new(false);
        let o = std::thread::scope(|s| {
            s.spawn(|| {
                while !listo.load(Ordering::Relaxed) {
                    std::hint::spin_loop();
                }
                std::thread::sleep(std::time::Duration::from_micros(i * 60));
                let otro = f.with_file_name("temporal");
                fs::write(&otro, format!("valioso {i}")).unwrap();
                fs::rename(&otro, &f).unwrap();
            });
            t.ejecutar(p.id, Modo::Papelera, &[p.elementos[0].id], &NO, &mut |_| {
                listo.store(true, Ordering::Relaxed);
            })
            .unwrap()
        });
        let en_sitio = fs::read_to_string(&f).unwrap_or_default() == format!("valioso {i}");
        let e = &o.elementos[0];
        assert!(en_sitio || e.restaurable, "{i}: {e:?}");
        let r = t.restaurar(&[e.id], true, &NO, &mut nada).unwrap();
        assert!(e.estado != E::EnPapelera || r[0].elementos[0].estado == E::Restaurado);
        assert!(
            fs::read_dir(f.parent().unwrap()).unwrap().any(|x| {
                fs::read_to_string(x.unwrap().path()).unwrap() == format!("valioso {i}")
            })
        );
        fs::remove_dir_all(f.parent().unwrap()).unwrap();
        fs::create_dir(f.parent().unwrap()).unwrap();
    }
}

/// Lo ejecuta un proceso hijo que muere en el paso indicado.
#[test]
fn hijo_que_muere() {
    let Ok(orden) = std::env::var("DISKSPACE_MUERE") else {
        return;
    };
    let v: Vec<&str> = orden.split('|').collect();
    let [raiz, accion, paso, vez] = v[..] else {
        panic!()
    };
    let (raiz, vez) = (PathBuf::from(raiz), vez.parse::<u32>().unwrap());
    let paso = paso.to_owned();
    let van = Arc::new(AtomicU32::new(0));
    let (mut t, _) = abrir(
        &raiz,
        Box::new(move |p| {
            if format!("{p:?}") == paso && van.fetch_add(1, Ordering::Relaxed) + 1 == vez {
                std::process::abort();
            }
        }),
    );
    let previas = t.historial().unwrap();
    let ids: Vec<u32> = previas
        .iter()
        .flat_map(|o| &o.elementos)
        .map(|e| e.id)
        .collect();
    match accion {
        "restaurar" => drop(t.restaurar(&ids, false, &NO, &mut nada)),
        "vaciar" => drop(t.vaciar(&ids, &NO, &mut nada)),
        _ => {
            let c = ["uno", "dos"].map(|n| candidato(&raiz.join("ana").join(n), Veredicto::Listo));
            let p = t.planificar(c.into()).unwrap();
            let modo = if accion == "papelera" {
                Modo::Papelera
            } else {
                Modo::Definitivo
            };
            let ids: Vec<u32> = p.elementos.iter().map(|e| e.id).collect();
            drop(t.ejecutar(p.id, modo, &ids, &NO, &mut nada));
        }
    }
    // Llegar aquí significa que ese paso no existe.
    std::process::exit(7);
}

fn morir(raiz: &Path, accion: &str, paso: &str, vez: u32) {
    let r = lanzar(|| {
        std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "pruebas::hijo_que_muere", "--nocapture"])
            .env(
                "DISKSPACE_MUERE",
                format!("{}|{accion}|{paso}|{vez}", raiz.display()),
            )
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::piped())
            .spawn()
    })
    .unwrap()
    .wait_with_output()
    .unwrap();
    assert!(!r.status.success());
    assert_ne!(r.status.code(), Some(7), "{accion}: nunca pasa por {paso}");
    assert_ne!(
        r.status.code(),
        Some(101),
        "{}",
        String::from_utf8_lossy(&r.stderr)
    );
}

fn dos_carpetas() -> (Banco, Foto) {
    let b = Banco::nuevo();
    for n in ["uno", "dos"] {
        b.archivo(&format!("{n}/a"), n);
        b.archivo(&format!("{n}/sub/b"), "más");
    }
    let f = foto(&b.casa);
    (b, f)
}

/// Cierre forzado en cada paso de ir a la papelera y de volver: al abrir de
/// nuevo se sabe dónde está cada cosa y todo se puede devolver.
#[test]
fn un_cierre_forzado_no_pierde_nada() {
    let mut casos = vec![("papelera", "Registrado"), ("papelera", "Movido")];
    if cfg!(target_os = "linux") {
        casos.extend([("papelera", "FichaCreada"), ("papelera", "FichaEscrita")]);
    }
    casos.extend([("restaurar", "Registrado"), ("restaurar", "Devuelto")]);
    for (accion, paso) in casos {
        for vez in [1, 2] {
            let (b, antes) = dos_carpetas();
            if accion == "restaurar" {
                let (x, y) = (b.casa.join("uno"), b.casa.join("dos"));
                b.hacer(&mut b.taller(), &[&x, &y], Modo::Papelera, || {});
            }
            morir(b.raiz(), accion, paso, vez);
            let (mut t, estado) = abrir(b.raiz(), Box::new(|_| ()));
            let caso = format!("{accion}, {paso}, {vez}");
            assert_eq!(estado.reconciliadas.len(), 1, "{caso}");
            let o = &estado.reconciliadas[0];
            assert!(o.interrumpida);
            for e in &o.elementos {
                let en_sitio = b.casa.join(&e.nombre.es).exists();
                let bien = match e.estado {
                    E::EnPapelera => e.restaurable && !en_sitio,
                    E::Omitido => e.motivo == Some(M::Interrumpido) && en_sitio,
                    E::Restaurado => en_sitio,
                    _ => false,
                };
                assert!(bien, "{caso}: {e:?}");
            }
            // Al reabrir ya no queda nada pendiente.
            drop(t);
            let (t2, estado) = abrir(b.raiz(), Box::new(|_| ()));
            assert!(estado.reconciliadas.is_empty());
            t = t2;
            let ids: Vec<u32> = o.elementos.iter().map(|e| e.id).collect();
            t.restaurar(&ids, false, &NO, &mut nada).unwrap();
            assert_eq!(foto(&b.casa), antes, "{caso}");
            #[cfg(target_os = "linux")]
            assert_eq!(
                fs::read_dir(b.raiz().join("Papelera/info"))
                    .unwrap()
                    .count(),
                0,
                "{caso}: no quedan fichas sueltas"
            );
        }
    }
}

/// Cierre forzado durante un borrado definitivo: se dice qué falta y no se
/// anuncia como borrado algo que sigue ahí.
#[test]
fn un_cierre_forzado_al_borrar_se_explica() {
    for accion in ["definitivo", "vaciar"] {
        for (paso, vez, esperado) in [
            (
                "Registrado",
                1,
                if accion == "vaciar" {
                    E::EnPapelera
                } else {
                    E::Omitido
                },
            ),
            ("BorradaUnaParte", 1, E::AMedias),
            ("BorradaUnaParte", 3, E::AMedias),
            ("Borrado", 1, E::Borrado),
        ] {
            let (b, _) = dos_carpetas();
            if accion == "vaciar" {
                let (x, y) = (b.casa.join("uno"), b.casa.join("dos"));
                b.hacer(&mut b.taller(), &[&x, &y], Modo::Papelera, || {});
            }
            morir(b.raiz(), accion, paso, vez);
            let (mut t, estado) = abrir(b.raiz(), Box::new(|_| ()));
            let o = &estado.reconciliadas[0];
            let e = &o.elementos[0];
            assert_eq!(e.estado, esperado, "{accion}, {paso}, {vez}");
            assert_eq!(e.restaurable, esperado == E::EnPapelera);
            if accion == "vaciar" {
                // Lo que quedó se puede terminar de vaciar.
                let ids: Vec<u32> = o.elementos.iter().map(|e| e.id).collect();
                let r = t.vaciar(&ids, &NO, &mut nada).unwrap();
                assert!(
                    r[0].elementos.iter().all(|e| e.estado == E::Borrado),
                    "{r:?}"
                );
            } else {
                assert_eq!(o.elementos[1].motivo, Some(M::Interrumpido));
                assert!(
                    b.casa
                        .join(&o.elementos[1].nombre.es)
                        .join("sub/b")
                        .exists()
                );
            }
        }
    }
}

/// Sustitución entre la última comprobación y el movimiento: lo que no se
/// revisó vuelve a su sitio.
#[cfg(target_os = "linux")]
#[test]
fn una_sustitucion_en_el_ultimo_instante_se_deshace() {
    use crate::mover::{DESPUES, ENTRE};
    let b = Banco::nuevo();
    let f = b.archivo("d/a", "revisado");
    let otro = b.archivo("d/otro", "valioso");
    let mut t = b.taller();
    let (g, h) = (f.clone(), otro.clone());
    let o = b.hacer(&mut t, &[&f], Modo::Papelera, || {
        ENTRE.set(Some(Box::new(move || fs::rename(&h, &g).unwrap())));
    });
    let e = &o.elementos[0];
    assert_eq!((e.estado, e.motivo), (E::Omitido, Some(M::Cambiado)));
    assert_eq!(fs::read_to_string(&f).unwrap(), "valioso");
    let fichas = || {
        fs::read_dir(b.raiz().join("Papelera/info"))
            .unwrap()
            .count()
    };
    assert_eq!(fichas(), 0);

    // Y si además no se puede devolver, queda en la papelera, anotado y recuperable.
    let g = b.archivo("m/x/a", "revisado");
    let x = b.casa.join("m/x");
    let o = b.hacer(&mut t, &[&x], Modo::Papelera, || {
        let (y, casa) = (x.clone(), b.casa.clone());
        ENTRE.set(Some(Box::new(move || {
            fs::rename(&y, casa.join("m/original")).unwrap();
            fs::create_dir(&y).unwrap();
            fs::write(y.join("nuevo"), "valioso").unwrap();
        })));
        // Y en cuanto sale, vuelve a ocupar su sitio.
        let x = x.clone();
        DESPUES.set(Some(Box::new(move || fs::create_dir(&x).unwrap())));
    });
    let e = &o.elementos[0];
    assert!(!g.exists());
    assert!(e.restaurable && e.motivo.is_some(), "{e:?}");
    let r = t.restaurar(&[e.id], true, &NO, &mut nada).unwrap();
    assert_eq!(r[0].elementos[0].estado, E::Restaurado);
    let nuevo = b.casa.join("m/x (restaurado)/nuevo");
    assert_eq!(fs::read_to_string(nuevo).unwrap(), "valioso");
}

/// Otro programa vacía la papelera o la app no llegó a anotar dónde quedó algo.
#[cfg(target_os = "linux")]
#[test]
fn lo_que_ya_no_esta_se_dice() {
    let b = Banco::nuevo();
    let v = ["a", "b"].map(|n| b.archivo(&format!("d/{n}"), n));
    let mut t = b.taller();
    let o = b.hacer(&mut t, &[&v[0], &v[1]], Modo::Papelera, || {});
    let p = b.raiz().join("Papelera");
    fs::remove_file(p.join("files/a")).unwrap();
    fs::remove_file(p.join("files/b")).unwrap();
    let h = t.historial().unwrap();
    assert!(h[0].elementos.iter().all(|e| !e.restaurable));
    let r = t
        .restaurar(&[o.elementos[0].id], true, &NO, &mut nada)
        .unwrap();
    let r2 = t.vaciar(&[o.elementos[1].id], &NO, &mut nada).unwrap();
    for o in [&r[0].elementos[0], &r2[0].elementos[1]] {
        assert_eq!(o.estado, E::Perdido);
    }
    // Lo que ya está en una papelera no se vuelve a enviar.
    let f = b.archivo(".Trash-1000/files/x", "x");
    let c = candidato(&f, Veredicto::DecideTu);
    let q = t.planificar(vec![c]).unwrap();
    assert_eq!(q.elementos[0].motivo, Some(M::YaEnPapelera));
    // La papelera encuentra por identidad algo que no se anotó.
    let g = b.archivo("d/c", "c");
    let o = Objetivo {
        ruta: &g,
        id: crate::mover::identidad(&g).unwrap(),
    };
    let s = papelera(b.raiz());
    assert!(s.buscar(o).is_none());
    let l = s.enviar(o, &mut |_| Ok(()), &|_| ()).unwrap();
    assert_eq!(s.buscar(o), Some(l));
}

/// Con el disco desconectado a mitad de algo no se dice que esté hecho ni
/// perdido: queda pendiente y se aclara cuando vuelve.
#[cfg(target_os = "linux")]
#[test]
fn un_disco_desconectado_deja_lo_pendiente_en_espera() {
    use diskspace_store::Elemento;
    for estado in [E::Moviendo, E::Restaurando, E::Borrando] {
        for vuelve_en_papelera in [true, false] {
            let b = Banco::nuevo();
            let f = b.archivo("d/a", "a");
            let mut t = b.taller();
            let o = b.hacer(&mut t, &[&f], Modo::Papelera, || {});
            let id = o.elementos[0].id;
            let en = b.raiz().join("Papelera/files/a");
            let fuera = b.raiz().join("fuera");
            fs::rename(&en, &fuera).unwrap();
            // El número que tenía el disco no es el de lo que hay ahora ahí.
            let e: Elemento = t.registro.elemento(id).unwrap().unwrap().1;
            let mut otro = Elemento { estado, ..e };
            otro.identidad.volumen ^= 1;
            t.registro.anotar(&otro).unwrap();
            drop(t);
            for _ in 0..2 {
                let (mut t, r) = abrir(b.raiz(), Box::new(|_| ()));
                assert!(r.reconciliadas.is_empty(), "{estado:?}");
                let x = &t.historial().unwrap()[0].elementos[0];
                assert_eq!((x.estado, x.motivo), (E::Perdido, Some(M::SinDisco)));
                assert!(!x.restaurable);
                t.restaurar(&[id], true, &NO, &mut nada).unwrap();
                t.vaciar(&[id], &NO, &mut nada).unwrap();
            }
            // Vuelve, con otro número.
            fs::rename(&fuera, if vuelve_en_papelera { &en } else { &f }).unwrap();
            let (mut t, r) = abrir(b.raiz(), Box::new(|_| ()));
            let x = &t.historial().unwrap()[0].elementos[0];
            if vuelve_en_papelera {
                assert_eq!(x.estado, E::EnPapelera, "{estado:?} {r:?}");
                assert_eq!(r.reconciliadas.len(), 1);
                t.restaurar(&[id], false, &NO, &mut nada).unwrap();
            } else if estado == E::Moviendo {
                assert_eq!((x.estado, x.motivo), (E::Omitido, Some(M::Interrumpido)));
            } else if estado == E::Restaurando {
                assert_eq!((x.estado, x.motivo), (E::Restaurado, None));
            }
            assert_eq!(fs::read_to_string(&f).unwrap(), "a");
        }
    }
}

#[test]
fn las_cuentas_y_los_limites() {
    let b = Banco::nuevo();
    let x = b.archivo("d/x", &"x".repeat(9000));
    fs::hard_link(&x, b.casa.join("d/y")).unwrap();
    b.archivo("e/z", &"z".repeat(9000));
    fs::hard_link(b.casa.join("e/z"), b.casa.join("fuera")).unwrap();
    let mut t = b.taller();
    let c = ["d", "e"].map(|n| candidato(&b.casa.join(n), Veredicto::Listo));
    let p = t.planificar(c.into()).unwrap();
    if cfg!(unix) {
        let de = |n: &str| p.elementos.iter().find(|e| e.nombre.es == n).unwrap();
        // Los dos nombres están dentro: se libera. Con uno fuera, no.
        assert!(de("d").recuperable >= 9000 && de("d").en_disco < 18000 + 8192);
        assert!(de("e").recuperable < 9000 && de("e").en_disco >= 9000);
    }
    assert!(
        t.ejecutar(p.id, Modo::Papelera, &[], &NO, &mut nada)
            .is_err()
    );
    assert_eq!(
        t.plan(p.id).unwrap(),
        p,
        "sin elegir nada, el plan no se gasta"
    );
    let muchos = vec![candidato(&x, Veredicto::Listo); 5001];
    assert!(
        t.planificar(muchos)
            .unwrap_err()
            .to_string()
            .contains("5000")
    );
    let p = t
        .planificar(vec![candidato(&b.casa.join("nada"), Veredicto::Listo)])
        .unwrap();
    assert_eq!(p.elementos[0].motivo, Some(M::Desaparecido));
    assert_eq!(t.rutas(&[999]).unwrap(), Vec::<PathBuf>::new());
}

/// Algo que se está escribiendo no se puede recordar: no hay foto que valga.
#[test]
fn lo_que_no_para_de_cambiar_no_entra() {
    let b = Banco::nuevo();
    let f = b.archivo("d/a", "x");
    let mut t = b.taller();
    let fin = AtomicBool::new(false);
    let (escritos, pausa) = (AtomicU64::new(0), AtomicU64::new(0));
    let motivo = std::thread::scope(|s| {
        s.spawn(|| {
            let mut antes = std::time::Instant::now();
            while !fin.load(Ordering::SeqCst) {
                let _ = fs::write(&f, "y");
                let ms = u64::try_from(antes.elapsed().as_millis()).unwrap_or(u64::MAX);
                antes = std::time::Instant::now();
                pausa.fetch_max(ms, Ordering::SeqCst);
                escritos.fetch_add(1, Ordering::SeqCst);
                std::thread::sleep(std::time::Duration::from_millis(3));
            }
        });
        let otra_escritura = || {
            let n = escritos.load(Ordering::SeqCst);
            while escritos.load(Ordering::SeqCst) < n + 2 {
                std::thread::yield_now();
            }
        };
        // Con el equipo cargado, quien escribe puede quedarse parado y el archivo
        // estar quieto de verdad. Solo vale un intento sin esas pausas.
        let r = (0..50).find_map(|_| {
            otra_escritura();
            pausa.store(0, Ordering::SeqCst);
            let p = t.planificar(vec![candidato(&b.casa.join("d"), Veredicto::Listo)]);
            otra_escritura();
            (pausa.load(Ordering::SeqCst) < 40).then_some(p)
        });
        fin.store(true, Ordering::SeqCst);
        r.map(|p| p.unwrap().elementos[0].motivo)
    });
    assert_eq!(motivo, Some(Some(M::EnUso)));
}

#[cfg(unix)]
#[test]
fn ilegible_y_raro_se_queda() {
    let b = Banco::nuevo();
    b.archivo("d/sub/a", "x");
    b.archivo("e/sub/a", "x");
    let _s = std::os::unix::net::UnixListener::bind(b.casa.join("zocalo")).unwrap();
    let mut t = b.taller();
    b.caja.permitir("ana/d/sub", false).unwrap();
    let c = [b.casa.join("d"), b.casa.join("zocalo")].map(|p| candidato(&p, Veredicto::Listo));
    let p = t.planificar(c.into()).unwrap();
    // Como administrador se puede leer todo: ahí esta parte no aplica.
    let puede = fs::read_dir(b.casa.join("d/sub")).is_ok();
    b.caja.permitir("ana/d/sub", true).unwrap();
    let motivos: Vec<_> = p.elementos.iter().map(|e| e.motivo).collect();
    assert!(
        motivos.contains(&Some(M::Otro)) && (puede || motivos.contains(&Some(M::Ilegible))),
        "{motivos:?}"
    );
    // Una carpeta de solo lectura se puede vaciar si es de la persona.
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(b.casa.join("e/sub"), fs::Permissions::from_mode(0o555)).unwrap();
    let o = b.hacer(&mut t, &[&b.casa.join("e")], Modo::Definitivo, || {});
    assert_eq!(o.elementos[0].estado, E::Borrado);
}

#[test]
fn cada_fallo_del_sistema_tiene_su_explicacion() {
    use std::io::{Error, ErrorKind as K};
    for (k, m) in [
        (K::NotFound, M::Desaparecido),
        (K::PermissionDenied, M::SinPermiso),
        (K::StorageFull, M::DiscoLleno),
        (K::AlreadyExists, M::DestinoOcupado),
        (K::CrossesDevices, M::OtroVolumen),
        (K::ResourceBusy, M::EnUso),
        (K::NotADirectory, M::Cambiado),
        (K::Other, M::Otro),
    ] {
        assert_eq!(Fallo::from(Error::from(k)).motivo, m);
    }
    let f = Fallo::from(diskspace_store::Error::MasNuevo);
    assert!(f.to_string().contains("más nueva"));
    // Abrir de verdad, con la papelera del sistema, no toca nada.
    let b = Banco::nuevo();
    let (t, e) = Taller::abrir(&b.raiz().join("datos"), contexto(&b.casa)).unwrap();
    assert!(e.fallo.is_none() && t.historial().unwrap().is_empty());
}

fn nombre() -> impl Strategy<Value = String> {
    prop_oneof![
        "[a-zA-Z0-9]{1,12}",
        "[a-z]{1,6} [a-z]{1,6}\\.(txt|dat|js)",
        Just("مجلد".to_owned()),
        Just("ファイル🗂.txt".to_owned()),
        Just("año nuevo %41".to_owned()),
        Just("n".repeat(200)),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig { cases: if cfg!(windows) { 12 } else { 48 }, failure_persistence: None, ..ProptestConfig::default() })]

    /// Ejecutar y restaurar devuelve contenido, nombre y ubicación.
    #[test]
    fn ida_y_vuelta(
        arbol in prop::collection::btree_map(prop::collection::vec(nombre(), 1..4), "[ -~]{0,40}", 1..10),
        otra in any::<bool>(),
    ) {
        let b = Banco::nuevo();
        let mut raices = std::collections::BTreeSet::new();
        for (partes, texto) in &arbol {
            let p: PathBuf = partes.iter().collect();
            let p = b.casa.join("zona").join(p);
            // Si un nombre ya es un archivo, no puede ser también carpeta.
            if fs::create_dir_all(p.parent().unwrap()).is_ok() && !p.exists() {
                escribir(&p, texto);
                raices.insert(b.casa.join("zona").join(&partes[0]));
            }
        }
        let antes = foto(&b.casa);
        let mut t = b.taller();
        let l: Vec<&Path> = raices.iter().map(PathBuf::as_path).collect();
        let o = b.hacer(&mut t, &l, Modo::Papelera, || {});
        for e in &o.elementos {
            prop_assert_eq!(e.estado, E::EnPapelera, "{:?}", e);
        }
        prop_assert!(l.iter().all(|p| !p.exists()));
        let ids: Vec<u32> = o.elementos.iter().map(|e| e.id).collect();
        t.restaurar(&ids, otra, &NO, &mut nada).unwrap();
        prop_assert_eq!(foto(&b.casa), antes);
    }

    /// Ninguna ruta protegida entra en un plan ejecutable, diga lo que diga
    /// quien lo pide.
    #[test]
    fn lo_protegido_no_se_retira(
        cual in 0..10usize, dentro in 0..3usize, definitivo in any::<bool>(),
        v in prop_oneof![Just(Veredicto::Listo), Just(Veredicto::Regenerable), Just(Veredicto::DecideTu)],
    ) {
        let malos = [".ssh/k", ".gnupg/k", ".git/HEAD", "x/.git/config", "a.kdbx", "b/c/clave.ppk",
            ".aws/credentials", ".thunderbird/p/m", ".mozilla/firefox/p/places.sqlite", "app.diskspace.desktop/historial.db"];
        let b = Banco::nuevo();
        let base = ["", "caja/", "caja/otra/"][dentro];
        let f = b.archivo(&format!("{base}{}", malos[cual]), "valioso");
        // El navegador y el correo se reconocen por su sitio en la carpeta personal.
        let antes = foto(&b.casa);
        let mut t = b.taller();
        // El archivo y todas las carpetas que lo contienen.
        let c = f.ancestors().take_while(|p| p.starts_with(b.raiz())).map(|p| candidato(p, v)).collect();
        let p = t.planificar(c).unwrap();
        prop_assert!(p.elementos.iter().all(|e| e.motivo.is_some()), "{:?}", p.elementos);
        let ids: Vec<u32> = p.elementos.iter().map(|e| e.id).collect();
        let modo = if definitivo { Modo::Definitivo } else { Modo::Papelera };
        t.ejecutar(p.id, modo, &ids, &NO, &mut nada).unwrap();
        prop_assert_eq!(foto(&b.casa), antes);
    }
}

/// Discos de verdad. Los prepara `scripts/probar-limpieza.sh`: fuera de ese
/// contenedor no hace nada.
#[cfg(target_os = "linux")]
mod discos {
    use super::*;

    fn preparado() -> bool {
        std::env::var_os("DISKSPACE_DISCOS").is_some()
    }

    fn sistema(p: &Path) -> Box<dyn Papelera> {
        papelera_en(p)
    }

    fn taller(datos: &Path) -> Taller {
        let casa = Path::new("/casa");
        let p = sistema(Path::new("/casa/.local/share/Trash"));
        Taller::con(datos, contexto(casa), p, Box::new(|_| ()))
            .unwrap()
            .0
    }

    fn hacer(t: &mut Taller, p: &Path, m: Modo) -> Operacion {
        let plan = t.planificar(vec![candidato(p, Veredicto::Listo)]).unwrap();
        t.ejecutar(plan.id, m, &[plan.elementos[0].id], &NO, &mut nada)
            .unwrap()
    }

    /// Otro disco usa su propia papelera, y otros programas la entienden.
    #[test]
    fn cada_disco_tiene_su_papelera() {
        if !preparado() {
            return;
        }
        let mut t = taller(Path::new("/casa/datos1"));
        fs::create_dir_all("/usb/mis cosas/ñ").unwrap();
        fs::write("/usb/mis cosas/ñ/a%b.txt", "hola").unwrap();
        let p = Path::new("/usb/mis cosas/ñ");
        let o = hacer(&mut t, p, Modo::Papelera);
        assert_eq!(o.elementos[0].estado, E::EnPapelera, "{o:?}");
        let info = fs::read_to_string("/usb/.Trash-1000/info/ñ.trashinfo").unwrap();
        assert!(info.contains("\nPath=mis%20cosas/%C3%B1\n"), "{info}");
        let lista =
            diskspace_pruebas::ejecutar("gio", &["trash".as_ref(), "--list".as_ref()]).unwrap();
        let lista = String::from_utf8_lossy(&lista.stdout).into_owned();
        eprintln!("gio trash --list: {lista}");
        t.restaurar(&[o.elementos[0].id], false, &NO, &mut nada)
            .unwrap();
        assert_eq!(
            fs::read_to_string("/usb/mis cosas/ñ/a%b.txt").unwrap(),
            "hola"
        );
    }

    /// Un disco donde no se puede crear papelera: se dice y no se borra.
    #[test]
    fn un_disco_sin_papelera() {
        if !preparado() {
            return;
        }
        let mut t = taller(Path::new("/casa/datos2"));
        let f = Path::new("/raro/mio/a");
        fs::create_dir(f.parent().unwrap()).unwrap();
        fs::write(f, "x").unwrap();
        // En la raíz de este disco no se puede escribir.
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions("/raro", fs::Permissions::from_mode(0o555)).unwrap();
        let o = hacer(&mut t, f, Modo::Papelera);
        assert_eq!(o.elementos[0].motivo, Some(M::SinPapelera), "{o:?}");
        assert!(f.exists());
        let o = hacer(&mut t, f, Modo::Definitivo);
        assert_eq!(o.elementos[0].estado, E::Borrado);
    }

    /// Con el disco lleno no cabe ni la ficha: el archivo se queda.
    #[test]
    fn con_el_disco_lleno_no_se_pierde_nada() {
        if !preparado() {
            return;
        }
        let mut t = taller(Path::new("/casa/datos3"));
        let f = Path::new("/lleno/d/valioso");
        fs::create_dir_all(f.parent().unwrap()).unwrap();
        fs::write(f, "x").unwrap();
        let relleno = fs::write("/lleno/relleno", vec![1u8; 8 << 20]);
        assert!(relleno.is_err());
        let o = hacer(&mut t, f, Modo::Papelera);
        assert_eq!(
            (o.elementos[0].estado, o.elementos[0].motivo),
            (E::Omitido, Some(M::DiscoLleno)),
            "{o:?}"
        );
        assert_eq!(fs::read_to_string(f).unwrap(), "x");
        // Borrar para siempre sí funciona, y es la salida que se ofrece.
        let o = hacer(&mut t, Path::new("/lleno/relleno"), Modo::Definitivo);
        assert_eq!(o.elementos[0].estado, E::Borrado);
        assert!(o.medido.unwrap() > 0);
    }

    /// Si el registro no cabe en el disco, no se toca nada.
    #[test]
    fn sin_registro_no_se_actua() {
        if !preparado() {
            return;
        }
        let d = Path::new("/registro/datos");
        let f = Path::new("/casa/sr/a");
        fs::create_dir_all(f.parent().unwrap()).unwrap();
        fs::write(f, "x").unwrap();
        let mut t = taller(d);
        let plan = t.planificar(vec![candidato(f, Veredicto::Listo)]).unwrap();
        let _ = fs::write("/registro/relleno", vec![1u8; 8 << 20]);
        let r = t.ejecutar(
            plan.id,
            Modo::Papelera,
            &[plan.elementos[0].id],
            &NO,
            &mut nada,
        );
        eprintln!("registro sin espacio: {r:?}");
        match r {
            Err(e) => assert_eq!(e.motivo, M::DiscoLleno, "{e}"),
            Ok(o) => assert!(o.elementos[0].restaurable),
        }
        drop(t);
        fs::remove_file("/registro/relleno").unwrap();
        // Con espacio otra vez, el archivo está en un sitio conocido.
        let mut t = taller(d);
        let v: Vec<u32> = t
            .historial()
            .unwrap()
            .iter()
            .flat_map(|o| &o.elementos)
            .map(|e| e.id)
            .collect();
        t.restaurar(&v, false, &NO, &mut nada).unwrap();
        assert_eq!(fs::read_to_string(f).unwrap(), "x");
    }

    /// Carpetas en solo lectura, como la caché de módulos de Go.
    #[test]
    fn carpetas_de_solo_lectura() {
        use std::os::unix::fs::PermissionsExt;
        if !preparado() {
            return;
        }
        let mut t = taller(Path::new("/casa/datos4"));
        let d = Path::new("/casa/go/mod");
        fs::create_dir_all(d.join("x@v1")).unwrap();
        fs::write(d.join("x@v1/a.go"), "package x").unwrap();
        fs::set_permissions(d.join("x@v1"), fs::Permissions::from_mode(0o555)).unwrap();
        let o = hacer(&mut t, d, Modo::Papelera);
        assert_eq!(o.elementos[0].estado, E::EnPapelera, "{o:?}");
        t.restaurar(&[o.elementos[0].id], false, &NO, &mut nada)
            .unwrap();
        assert!(d.join("x@v1/a.go").exists());
        let o = hacer(&mut t, d, Modo::Definitivo);
        assert_eq!(o.elementos[0].estado, E::Borrado, "{o:?}");
        assert!(!d.exists());
        // En una carpeta ajena no se puede: se explica y se queda.
        fs::create_dir_all("/casa/fija/d").unwrap();
        fs::set_permissions("/casa/fija", fs::Permissions::from_mode(0o555)).unwrap();
        for m in [Modo::Papelera, Modo::Definitivo] {
            let o = hacer(&mut t, Path::new("/casa/fija/d"), m);
            assert_eq!(
                (o.elementos[0].estado, o.elementos[0].motivo),
                (E::Omitido, Some(M::SinPermiso)),
                "{m:?} {o:?}"
            );
        }
        assert!(Path::new("/casa/fija/d").exists());
    }

    /// Un disco que desaparece: nada se da por hecho.
    #[test]
    fn otro_disco_dentro_no_entra() {
        if !preparado() {
            return;
        }
        let mut t = taller(Path::new("/casa/datos5"));
        // `/casa/fuera/disco` es otro volumen montado dentro.
        let p = t
            .planificar(vec![candidato(Path::new("/casa/fuera"), Veredicto::Listo)])
            .unwrap();
        assert_eq!(p.elementos[0].motivo, Some(M::OtroVolumen), "{p:?}");
    }
}
