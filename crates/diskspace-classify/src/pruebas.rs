//! Garantías del catálogo y del modelo.

use crate::buscador::{Buscador, Vecindad};
use crate::modelo::{Hechos, internas};
use crate::*;
use diskspace_core::{
    Consulta, EstadoEvidencia as E, Evidencia, Orden, TipoEvidencia as T, Veredicto, decidir,
};
use diskspace_pruebas::Caja;
use diskspace_scan::{Analisis, Control, Opciones, RAIZ, analizar};
use proptest::prelude::*;

fn contexto(so: So) -> Contexto {
    Contexto::habitual(
        so,
        match so {
            So::Linux => "/home/ana",
            So::MacOs => "/Users/ana",
            So::Windows => r"C:\Users\ana",
        },
    )
}

/// Qué regla reconoce un caso escrito como `sistema:ruta + vecino > contenido`.
fn reconoce(caso: &str) -> Vec<(So, Option<&'static str>)> {
    let (so, resto) = caso.split_once(':').unwrap();
    let sistemas = match so {
        "linux" => vec![So::Linux],
        "macos" => vec![So::MacOs],
        "windows" => vec![So::Windows],
        "all" => vec![So::Linux, So::MacOs, So::Windows],
        _ => panic!("sistema desconocido en «{caso}»"),
    };
    let (resto, dentro) = resto
        .split_once(" > ")
        .map_or((resto, vec![]), |(r, d)| (r, d.split(" > ").collect()));
    let mut trozos = resto.split(" + ");
    let ruta = trozos.next().unwrap().trim();
    let vecinos: Vec<&str> = trozos.collect();
    sistemas
        .into_iter()
        .map(|so| {
            let c = contexto(so);
            let ruta = match ruta.strip_prefix('~') {
                Some(r) => format!(
                    "{}{r}",
                    if so == So::Windows {
                        "C:/Users/ana"
                    } else if so == So::MacOs {
                        "/Users/ana"
                    } else {
                        "/home/ana"
                    }
                ),
                None => ruta.to_owned(),
            };
            let partes = so.partes(&ruta);
            let b = Buscador::nuevo(&CATALOGO, &c);
            let ultimo = partes.last().unwrap();
            let carpeta = !ultimo.rsplit_once('.').is_some_and(|(x, e)| {
                !x.is_empty() && e.len() <= 8 && e != "bin" && e != "algo" && e != "old"
            });
            let v = Vecindad {
                hermano: &|s| vecinos.contains(&s),
                dentro: &|s| dentro.contains(&s),
            };
            // El filtro rápido no puede descartar nada que la regla aceptaría.
            let r = b.regla(&partes, carpeta, &v);
            let madre = partes.len().checked_sub(2).map_or("", |i| &partes[i]);
            assert!(
                r.is_none() || b.posible(ultimo, madre, carpeta, !dentro.is_empty()),
                "{caso}"
            );
            (so, r.map(|i| CATALOGO.reglas[i].id.as_str()))
        })
        .collect()
}

#[test]
fn cada_regla_cumple_sus_casos() {
    assert!(CATALOGO.reglas.len() > 80);
    for r in &CATALOGO.reglas {
        for caso in &r.tests.r#match {
            for (so, id) in reconoce(caso) {
                assert_eq!(id, Some(r.id.as_str()), "{caso} en {so:?}");
            }
        }
        for caso in &r.tests.no_match {
            for (so, id) in reconoce(caso) {
                assert_ne!(id, Some(r.id.as_str()), "{caso} en {so:?}");
            }
        }
        for b in &r.tests.blocked {
            let mut h = Hechos {
                quieto: Some(i64::MAX / 2),
                proyecto: Some(i64::MAX / 2),
                lockfile: true,
                nube: false,
            };
            let libre = decidir(Some(r.base_verdict), &internas(Some(r), h));
            assert!(
                libre == r.base_verdict || !r.verified,
                "{}: sin bloqueos debe dar su veredicto base",
                r.id
            );
            let mut ev = Vec::new();
            match b.as_str() {
                "open" => ev.push(Evidencia::nueva(T::Abierto, E::EnContra)),
                "recent" => h.quieto = Some(0),
                "active" => h.proyecto = Some(0),
                _ => h.lockfile = false,
            }
            ev.extend(internas(Some(r), h));
            let v = decidir(Some(r.base_verdict), &ev);
            let minimo = if b == "no-lockfile" {
                Veredicto::DecideTu
            } else {
                Veredicto::EnUso
            };
            assert!(v >= minimo, "{}: «{b}» debía frenarla y da {v:?}", r.id);
        }
    }
}

#[test]
fn el_esquema_rechaza_reglas_peligrosas() {
    let textos = include_str!("../../../rules/textos.toml");
    let buena = r#"
[[rule]]
id = "x"
version = 1
text = "cache"
app = "X"
category = "caches"
base_verdict = "listo"
source = "https://example.org"
quote = "x"
match = { paths = { linux = ["~/x"] } }
blockers = { open_handles = true }
tests = { match = ["linux:~/x"], no_match = ["linux:~/y"], blocked = ["open"] }
"#;
    assert!(cargar(textos, &[buena]).is_ok());
    for (de, a) in [
        ("quote = \"x\"", "quote = \"\""),
        ("https://", "http://"),
        ("version = 1", "version = 1\nverified = false"),
        ("version = 1", "version = 1\ncontainer = true"),
        ("version = 1", "version = 1\nsorpresa = 1"),
        (
            "{ paths = { linux = [\"~/x\"] } }",
            "{ dir_name = \"cache\" }",
        ),
        ("{ paths = { linux = [\"~/x\"] } }", "{ any_dir = true }"),
        ("no_match = [\"linux:~/y\"]", "no_match = []"),
        ("blocked = [\"open\"]", "blocked = [\"active\"]"),
        ("text = \"cache\"", "text = \"nada\""),
        ("app = \"X\"", ""),
    ] {
        assert!(
            cargar(textos, &[&buena.replace(de, a)]).is_err(),
            "debía rechazar: {a}"
        );
    }
    assert!(cargar(textos, &[buena, buena]).is_err(), "repetida");
}

proptest! {
    /// El analizador de reglas no entra en pánico con ninguna entrada.
    #[test]
    fn el_analizador_aguanta_basura(s in "\\PC{0,200}", t in "[\\[\\]={}\",a-z_\n ]{0,200}") {
        let _ = cargar(&s, &[&t]);
        let _ = cargar(include_str!("../../../rules/textos.toml"), &[&format!("[[rule]]\n{t}"), &s]);
    }
}

/// Un comprobador que no encuentra nada en contra.
struct Limpio;
impl Comprobador for Limpio {
    fn comprobar(&self, _: &Consultado<'_>) -> Vec<Evidencia> {
        vec![Evidencia::nueva(T::Abierto, E::AFavor)]
    }
}

const AHORA: i64 = 4_000_000_000;

pub(crate) fn montar(c: &Caja, casa: &str) -> (Analisis, Contexto, Modelo) {
    let a = analizar(
        c.ruta(),
        &Opciones::default(),
        &Control::default(),
        &mut |_, _| {},
    )
    .unwrap();
    let ctx = Contexto::habitual(So::actual(), &a.arbol.raiz().join(casa).to_string_lossy());
    let m = Modelo::nuevo(&a.arbol, &ctx, &CATALOGO, &Limpio, AHORA, false);
    (a, ctx, m)
}

fn todo() -> Consulta {
    Consulta {
        orden: Orden::EnDisco,
        desc: true,
        desde: 0,
        cuantos: 1000,
        veredicto: None,
    }
}

#[cfg(target_os = "linux")]
#[test]
fn un_equipo_de_ejemplo_se_entiende() {
    let c = Caja::nueva().unwrap();
    for p in ["uno", "dos"] {
        c.archivo(format!("ana/p/{p}/Cargo.toml"), 10).unwrap();
        c.archivo(format!("ana/p/{p}/target/debug/x.o"), 90_000)
            .unwrap();
    }
    c.archivo("ana/p/dos/.git/HEAD", 10).unwrap();
    c.archivo("ana/p/target/suelto.bin", 8_000).unwrap();
    c.archivo("ana/.npm/_cacache/a", 50_000).unwrap();
    c.archivo("ana/.npm/otro", 50).unwrap();
    c.archivo("ana/Documents/carta.pdf", 20_000).unwrap();
    c.archivo("ana/Downloads/a.deb", 30_000).unwrap();
    c.archivo("ana/Downloads/b.iso", 30_000).unwrap();
    c.archivo("ana/Downloads/foto.jpg", 5_000).unwrap();
    c.archivo("ana/.ssh/id_rsa", 400).unwrap();
    c.archivo("luis/x", 7_000).unwrap();
    let (a, ctx, mut m) = montar(&c, "ana");
    let capas = m.hijos(&a.arbol, &ctx, 0, &todo()).capas;
    let ver = |n: &str| {
        capas.iter().find(|c| c.nombre.es == n).unwrap_or_else(|| {
            panic!(
                "falta «{n}» en {:#?}",
                capas.iter().map(|c| &c.nombre.es).collect::<Vec<_>>()
            )
        })
    };
    let rust = ver("Compilación de 2 proyectos Rust");
    assert_eq!(
        (rust.veredicto, rust.elementos, rust.zona),
        (Veredicto::Regenerable, 2, diskspace_core::Zona::Desarrollo)
    );
    assert_eq!(
        ver("Paquetes descargados por npm").veredicto,
        Veredicto::Listo
    );
    assert_eq!(
        ver("Paquetes descargados por npm").zona,
        diskspace_core::Zona::Desarrollo
    );
    assert_eq!(
        ver("2 instaladores en Descargas").veredicto,
        Veredicto::DecideTu
    );
    assert_eq!(ver("Descargas").elementos, 1);
    assert_eq!(ver("p").veredicto, Veredicto::Protegido, "contiene un .git");
    assert_eq!(ver(".ssh").veredicto, Veredicto::Protegido);
    assert_eq!(ver("luis").veredicto, Veredicto::Protegido);
    assert_eq!(ver("Documentos").veredicto, Veredicto::DecideTu);

    // Dentro del grupo, cada proyecto con su nombre; dentro, archivos reales.
    let g = m.hijos(&a.arbol, &ctx, rust.id, &todo()).capas;
    assert_eq!(
        g.iter()
            .map(|c| c.nombre.es.as_str())
            .collect::<Vec<_>>()
            .len(),
        2
    );
    assert!(g.iter().any(|c| c.nombre.es == "uno"));
    let dentro = m.hijos(&a.arbol, &ctx, g[0].id, &todo()).capas;
    assert_eq!(
        (dentro[0].nombre.es.as_str(), dentro[0].veredicto),
        ("debug", Veredicto::Regenerable)
    );

    // El proyecto sin repositorio no hereda la protección del vecino.
    let p = m.hijos(&a.arbol, &ctx, ver("p").id, &todo()).capas;
    let de = |n: &str| p.iter().find(|c| c.nombre.es == n).unwrap().veredicto;
    assert_eq!(
        (de("dos"), de("uno"), de("target")),
        (
            Veredicto::Protegido,
            Veredicto::DecideTu,
            Veredicto::DecideTu
        )
    );

    let propuesta: Vec<_> = m.propuesta().into_iter().map(|c| c.nombre.es).collect();
    assert_eq!(propuesta, ["Paquetes descargados por npm"]);

    for id in capas
        .iter()
        .chain(&g)
        .chain(&dentro)
        .chain(&p)
        .map(|c| c.id)
    {
        let f = m.ficha(&a.arbol, &ctx, &CATALOGO, &Limpio, id).unwrap();
        for t in [&f.que_es, &f.propietario, &f.si_se_borra, &f.recuperar] {
            assert!(
                !t.es.is_empty() && !t.en.is_empty() && !t.es.contains('{') && !t.en.contains('{'),
                "{t:?}"
            );
        }
        assert!(!f.evidencias.is_empty());
    }
    assert!(
        m.ficha(&a.arbol, &ctx, &CATALOGO, &Limpio, 9_999_999)
            .is_none()
    );
    assert!(
        m.ficha(&a.arbol, &ctx, &CATALOGO, &Limpio, u32::MAX)
            .is_none()
    );
    assert!(m.ficha(&a.arbol, &ctx, &CATALOGO, &Limpio, 0).is_none());
}

/// Al abrir la ficha descubre un uso que antes no se veía.
#[cfg(target_os = "linux")]
struct Tardio;
#[cfg(target_os = "linux")]
impl Comprobador for Tardio {
    fn comprobar(&self, u: &Consultado<'_>) -> Vec<Evidencia> {
        Limpio.comprobar(u)
    }
    fn detallar(&self, _: &Consultado<'_>) -> Vec<Evidencia> {
        vec![
            Evidencia::nueva(T::Abierto, E::EnContra).con("Lo usa «x».", "“x” is using it."),
            Evidencia::nueva(T::ProyectoActivo, E::NoComprobable),
        ]
    }
}

#[cfg(target_os = "linux")]
#[test]
fn carpetas_traducidas_orden_y_comprobaciones_tardias() {
    use diskspace_core::Categoria;
    let c = Caja::nueva().unwrap();
    for (r, n) in [
        ("Descargas/a.deb", 9000),
        ("Papeles/informe.pdf", 100),
        ("musica/a.flac", 5000),
        ("musica/b.mp3", 9000),
        ("disco/x.qcow2", 9000),
        ("ia/m.gguf", 9000),
        ("datos/z.sqlite", 9000),
        ("copias/c.tar", 9000),
        ("cine/p.mkv", 9000),
        ("entorno/pyvenv.cfg", 10),
        ("entorno/lib/x.py", 9000),
        (".cache/pip/x", 9000),
        (".mozilla/firefox/a.default/places.sqlite", 9000),
        (".local/share/Trash/files/v", 9000),
    ] {
        c.archivo(format!("ana/{r}"), n).unwrap();
    }
    let a = analizar(
        c.ruta(),
        &Opciones::default(),
        &Control::default(),
        &mut |_, _| {},
    )
    .unwrap();
    let casa = a.arbol.raiz().join("ana");
    let mut ctx = Contexto::habitual(So::actual(), &casa.to_string_lossy());
    ctx.fijar("descargas", &casa.join("Descargas"));
    ctx.fijar("documentos", &casa.join("Papeles"));
    // Una configuración que apunta a la carpeta personal entera se ignora.
    let antes = format!("{ctx:?}");
    ctx.fijar("descargas", &casa);
    assert_eq!(format!("{ctx:?}"), antes);

    let mut m = Modelo::nuevo(&a.arbol, &ctx, &CATALOGO, &Tardio, AHORA, false);
    let capas = m.hijos(&a.arbol, &ctx, 0, &todo()).capas;
    let ver = |n: &str| {
        capas
            .iter()
            .find(|c| c.nombre.es.contains(n))
            .unwrap_or_else(|| panic!("falta «{n}»"))
    };
    assert_eq!(ver("nstalador").veredicto, Veredicto::DecideTu);
    assert_eq!(ver("Documentos").elementos, 1);
    assert_eq!(ver("Dependencias de un proyecto Python").elementos, 2);
    assert_eq!(ver(".mozilla").veredicto, Veredicto::Protegido);
    assert_eq!(
        ver("Disco de máquina virtual").veredicto,
        Veredicto::DecideTu
    );
    for (n, categoria) in [
        ("musica", Categoria::Audio),
        ("ia", Categoria::ModelosIa),
        ("datos", Categoria::BasesDatos),
        ("copias", Categoria::Comprimidos),
        ("cine", Categoria::Video),
    ] {
        let x = capas.iter().find(|c| c.nombre.es == n).unwrap();
        assert_eq!(
            (x.categoria, x.veredicto),
            (categoria, Veredicto::DecideTu),
            "{n}"
        );
        // La ficha dice que solo se guía por la extensión.
        let f = m.ficha(&a.arbol, &ctx, &CATALOGO, &Tardio, x.id).unwrap();
        assert!(f.que_es.es.contains("por su extensión"), "{}", f.que_es.es);
        assert!(f.fuente.is_none());
    }

    // El uso descubierto al abrir la ficha empeora su veredicto.
    let pip = ver("pip");
    assert_eq!(pip.veredicto, Veredicto::Listo);
    let f = m.ficha(&a.arbol, &ctx, &CATALOGO, &Tardio, pip.id).unwrap();
    assert_eq!(f.veredicto, Veredicto::EnUso);
    assert_eq!(
        f.evidencias.iter().filter(|e| e.tipo == T::Abierto).count(),
        1
    );
    assert!(f.fuente.is_some());

    // Cada orden, en los dos sentidos y por páginas, da siempre lo mismo.
    for orden in [
        Orden::EnDisco,
        Orden::Recuperable,
        Orden::Fecha,
        Orden::Nombre,
        Orden::Elementos,
    ] {
        for desc in [true, false] {
            let q = |desde, cuantos| Consulta {
                orden,
                desc,
                desde,
                cuantos,
                veredicto: None,
            };
            let v = m.hijos(&a.arbol, &ctx, 0, &q(0, 100)).capas;
            let mut p = Vec::new();
            for i in (0..v.len()).step_by(4) {
                p.extend(
                    m.hijos(&a.arbol, &ctx, 0, &q(u32::try_from(i).unwrap(), 4))
                        .capas,
                );
            }
            assert_eq!(v, p);
            let bien = v.windows(2).all(|w| {
                let (x, y) = if desc { (&w[1], &w[0]) } else { (&w[0], &w[1]) };
                match orden {
                    Orden::EnDisco => x.en_disco <= y.en_disco,
                    Orden::Recuperable => x.recuperable <= y.recuperable,
                    Orden::Fecha => x.fecha <= y.fecha,
                    Orden::Nombre => x.nombre.es.to_lowercase() <= y.nombre.es.to_lowercase(),
                    Orden::Elementos => x.elementos <= y.elementos,
                }
            });
            assert!(bien, "{orden:?} {desc}");
        }
    }
    let q = Consulta {
        veredicto: Some(Veredicto::Protegido),
        ..todo()
    };
    assert!(
        m.hijos(&a.arbol, &ctx, 0, &q)
            .capas
            .iter()
            .all(|c| c.veredicto == Veredicto::Protegido)
    );
    assert_eq!(m.hijos(&a.arbol, &ctx, 9_999_999, &todo()).total, 0);

    // Sin comprobar el sistema, nada está listo.
    let m = Modelo::nuevo(&a.arbol, &ctx, &CATALOGO, &SinComprobar, AHORA, true);
    assert!(m.propuesta().is_empty());
}

#[test]
fn lo_sincronizado_no_se_propone() {
    let r = CATALOGO
        .reglas
        .iter()
        .find(|r| r.base_verdict == Veredicto::Listo)
        .unwrap();
    let h = Hechos {
        quieto: Some(i64::MAX / 2),
        proyecto: Some(i64::MAX / 2),
        lockfile: true,
        nube: true,
    };
    assert!(decidir(Some(r.base_verdict), &internas(Some(r), h)) >= Veredicto::DecideTu);
}

/// Lo que no se puede leer podría esconder algo protegido.
#[cfg(target_os = "linux")]
#[test]
fn lo_ilegible_no_se_propone() {
    let c = Caja::nueva().unwrap();
    c.archivo("ana/.npm/_cacache/a", 50_000).unwrap();
    c.archivo("ana/.npm/_cacache/b/c", 500).unwrap();
    let ver = || {
        let (a, ctx, m) = montar(&c, "ana");
        let i = a
            .arbol
            .buscar(&a.arbol.raiz().join("ana/.npm/_cacache"))
            .unwrap();
        (
            m.de_nodo(&a.arbol, &ctx, i).unwrap().veredicto,
            m.propuesta().len(),
            a.problemas.len(),
        )
    };
    assert_eq!(ver(), (Veredicto::Listo, 1, 0));
    c.permitir("ana/.npm/_cacache/b", false).unwrap();
    let r = ver();
    c.permitir("ana/.npm/_cacache/b", true).unwrap();
    if r.2 == 0 {
        eprintln!("omitida: el administrador puede leerlo todo");
        return;
    }
    assert_eq!((r.0, r.1), (Veredicto::Protegido, 0));
}

const RUTAS: [&str; 14] = [
    "ana/.npm/_cacache/x",
    "ana/p/a/target/o",
    "ana/p/a/Cargo.toml",
    "ana/p/a/src/m.rs",
    "ana/p/a/.git/HEAD",
    "ana/p/b/node_modules/m/i.js",
    "ana/p/b/package.json",
    "ana/Documents/n/a.pdf",
    "ana/Downloads/x.iso",
    "ana/.cache/raro/y",
    "ana/.cache/pip/z",
    "luis/a",
    "ana/.local/share/Trash/files/v",
    "suelto.bin",
];

proptest! {
    #![proptest_config(ProptestConfig::with_cases(60))]

    /// Con cualquier mezcla de carpetas: cada byte se cuenta una sola vez, los
    /// hijos suman lo que dice su capa y nada protegido se puede proponer.
    #[test]
    fn cuadra_y_no_propone_lo_protegido(elegidos in prop::collection::vec((0usize..RUTAS.len(), 1usize..20_000), 1..16)) {
        let c = Caja::nueva().unwrap();
        for (i, n) in &elegidos { c.archivo(RUTAS[*i], *n).unwrap(); }
        let (a, ctx, mut m) = montar(&c, "ana");
        let total = a.arbol.ver(RAIZ).total;
        let zonas = m.zonas();
        prop_assert_eq!(zonas.iter().map(|z| u64::from(z.elementos)).sum::<u64>(), total.archivos);
        prop_assert_eq!(zonas.iter().map(|z| z.logico).sum::<u64>(), total.logico);
        let mut pendientes: Vec<_> = zonas;
        while let Some(x) = pendientes.pop() {
            let h = m.hijos(&a.arbol, &ctx, x.id, &todo());
            prop_assert_eq!(h.total, x.hijos, "{}", x.nombre.es);
            if h.total > 0 {
                prop_assert_eq!(h.capas.iter().map(|y| y.elementos).sum::<u32>(), x.elementos, "{}", x.nombre.es);
                prop_assert_eq!(h.capas.iter().map(|y| y.logico).sum::<u64>(), x.logico, "{}", x.nombre.es);
                // Un contenedor nunca parece más seguro que lo que lleva dentro.
                prop_assert!(h.capas.iter().all(|y| y.veredicto <= x.veredicto), "{}", x.nombre.es);
            }
            pendientes.extend(h.capas);
        }
        for p in m.propuesta() {
            let mut abajo = vec![p];
            while let Some(x) = abajo.pop() {
                prop_assert_eq!(x.veredicto, Veredicto::Listo);
                abajo.extend(m.hijos(&a.arbol, &ctx, x.id, &todo()).capas);
            }
        }
        // Mismo árbol, mismo resultado.
        let otra = Modelo::nuevo(&a.arbol, &ctx, &CATALOGO, &Limpio, AHORA, false);
        prop_assert_eq!(otra.resumen(50), m.resumen(50));
    }
}

/// Algo de fuera depende de `usada`, y un programa puede tener abierta la carpeta.
#[cfg(target_os = "linux")]
struct Mencion {
    usada: std::path::PathBuf,
    hereda: bool,
    abierta: bool,
}
#[cfg(target_os = "linux")]
impl Comprobador for Mencion {
    fn comprobar(&self, u: &Consultado<'_>) -> Vec<Evidencia> {
        let toca = self.usada.starts_with(&u.ruta) || u.ruta.starts_with(&self.usada);
        let en_contra = |t| Evidencia::nueva(t, E::EnContra);
        let mut v = Vec::new();
        if toca {
            v.push(en_contra(T::Referencia));
        }
        if toca && self.abierta {
            v.push(en_contra(T::Abierto));
        }
        v
    }
    fn localizar(&self, _: &Consultado<'_>) -> Option<Vec<Senal>> {
        Some(vec![Senal {
            ruta: self.usada.clone(),
            hereda: self.hereda,
        }])
    }
}

#[cfg(target_os = "linux")]
#[test]
fn una_mencion_bloquea_su_camino_y_se_puede_quitar() {
    use Veredicto::{DecideTu, EnUso};
    let c = Caja::nueva().unwrap();
    for r in ["usada/dentro/x.dat", "usada/y.dat", "libre/z.dat"] {
        c.archivo(format!("ana/cosas/{r}"), 9000).unwrap();
    }
    let (a, ctx, _) = montar(&c, "ana");
    let a = &a.arbol;
    let cosas = a.raiz().join("ana/cosas");
    // Veredictos de cosas, usada, usada/dentro y libre, y si la ficha dice que está liberada.
    let ver = |hereda, abierta, liberados: &[&str]| {
        let comp = Mencion {
            usada: cosas.join("usada"),
            hereda,
            abierta,
        };
        let l: Vec<_> = liberados
            .iter()
            .map(|r| a.buscar(&cosas.join(r)).unwrap())
            .collect();
        let mut m = Modelo::con_liberados(a, &ctx, &CATALOGO, &comp, AHORA, false, &l);
        let mut hijo = |de: u32, n: &str| {
            let v = m.hijos(a, &ctx, de, &todo()).capas;
            v.into_iter()
                .find(|c| c.nombre.es == n)
                .unwrap_or_else(|| panic!("falta «{n}»"))
        };
        let raiz = hijo(0, "cosas");
        let usada = hijo(raiz.id, "usada");
        let dentro = hijo(usada.id, "dentro");
        let libre = hijo(raiz.id, "libre");
        let ficha = |id| m.ficha(a, &ctx, &CATALOGO, &comp, id).unwrap();
        let f = ficha(libre.id);
        assert_eq!(
            f.veredicto, libre.veredicto,
            "hereda {hereda}, abierta {abierta}, {liberados:?}: {:#?}",
            f.evidencias
        );
        assert!(f.evidencias.iter().all(|e| e.tipo != T::Referencia));
        let f = ficha(usada.id);
        assert_eq!(f.veredicto, usada.veredicto);
        (
            [&raiz, &usada, &dentro, &libre].map(|c| c.veredicto),
            f.liberada,
        )
    };
    // Bloquea lo mencionado y las carpetas que lo contienen, no lo que está al lado.
    assert_eq!(
        ver(true, false, &[]),
        ([EnUso, EnUso, EnUso, DecideTu], false)
    );
    // Un acceso directo a una carpeta no alcanza a lo que hay dentro.
    assert_eq!(
        ver(false, false, &[]),
        ([EnUso, EnUso, DecideTu, DecideTu], false)
    );
    // Quitarlo en una parte no lo quita en la carpeta que la contiene.
    assert_eq!(
        ver(true, false, &["usada"]),
        ([EnUso, DecideTu, DecideTu, DecideTu], true)
    );
    assert_eq!(ver(true, false, &[""]), ([DecideTu; 4], true));
    // Lo que un programa tiene abierto sigue bloqueado aunque se haya pedido.
    assert_eq!(ver(true, true, &["usada"]).0[1], EnUso);
}
