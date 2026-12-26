use super::*;
use proptest::prelude::*;

fn piezas() -> impl Strategy<Value = Vec<Pieza>> {
    let v = prop::sample::select(vec![Veredicto::Listo, Veredicto::Regenerable]);
    let c = prop::sample::select(vec![
        Coste::Nada,
        Coste::Descarga,
        Coste::Trabajo,
        Coste::Mucho,
    ]);
    prop::collection::vec((v, c, 0u64..50), 0..14).prop_map(|v| {
        v.into_iter()
            .enumerate()
            .map(|(k, (v, c, bytes))| Pieza {
                k,
                bytes,
                grado: (v, c),
            })
            .collect()
    })
}

proptest! {
    #[test]
    fn la_propuesta_llega_si_se_puede_y_no_le_sobra_nada(p in piezas(), objetivo in 1u64..300) {
        let v = elegir(p.clone(), objetivo);
        let total: u64 = v.iter().map(|x| x.bytes).sum();
        let todo: u64 = p.iter().map(|x| x.bytes).sum();
        prop_assert_eq!(total >= objetivo, todo >= objetivo);
        if todo < objetivo {
            prop_assert_eq!(total, todo);
        } else {
            for x in &v {
                prop_assert!(total - x.bytes < objetivo, "sobra {:?}", x);
            }
            // No sube de grado si con los anteriores bastaba.
            let peor = v.iter().map(|x| x.grado).max().unwrap();
            let antes: u64 = p.iter().filter(|x| x.grado < peor).map(|x| x.bytes).sum();
            prop_assert!(antes < objetivo);
        }
        let mut otra = p;
        otra.reverse();
        prop_assert_eq!(elegir(otra, objetivo), v, "el orden de entrada no cambia nada");
    }
}

fn disco() -> (
    diskspace_pruebas::Caja,
    diskspace_scan::Analisis,
    Contexto,
    Modelo,
) {
    let c = diskspace_pruebas::Caja::nueva().unwrap();
    for (r, n) in [
        ("ana/Pictures/Año nuevo/playa.jpg", 60_000),
        ("ana/Pictures/copia/playa.jpg", 60_000),
        ("ana/Videos/boda.mkv", 300_000),
        ("ana/.cache/pip/x.whl", 90_000),
        ("ana/.config/app/playa.jpg", 60_000),
        ("ana/web/.git/HEAD", 30),
        ("ana/web/package.json", 30),
        ("ana/web/package-lock.json", 30),
        ("ana/web/logo.png", 60_000),
        ("ana/web/node_modules/a/i.js", 150_000),
        ("ana/web/api/Cargo.toml", 30),
        ("ana/web/api/target/bin", 200_000),
        ("ana/suelto/Cargo.toml", 30),
        ("ana/suelto/target/bin", 120_000),
        ("ana/.programa/mod/package.json", 30),
        ("ana/.programa/mod/node_modules/b.js", 5_000),
    ] {
        c.archivo(r, n).unwrap();
    }
    let (a, ctx, m) = crate::pruebas::montar(&c, "ana");
    (c, a, ctx, m)
}

fn nombres(m: &mut Modelo, a: &Arbol, c: &Contexto, texto: &str) -> Vec<String> {
    let q = Busqueda {
        texto: texto.into(),
        orden: Orden::EnDisco,
        desc: true,
        desde: 0,
        cuantos: 100,
    };
    let r = m.buscar(a, c, &q, Unidades::Decimales);
    assert_eq!(r.total as usize, r.hallazgos.len());
    let mut v: Vec<String> = r
        .hallazgos
        .into_iter()
        .map(|h| h.lugar.rsplit(['/', '\\']).next().unwrap().to_owned() + "/" + &h.capa.nombre.es)
        .collect();
    v.sort();
    v
}

#[test]
fn se_encuentra_por_nombre_ruta_y_filtros() {
    let (_c, an, ctx, mut m) = disco();
    let a = &an.arbol;
    let mut b = |t: &str| nombres(&mut m, a, &ctx, t);
    assert_eq!(
        b("PLAYA"),
        ["Año nuevo/playa.jpg", "app/playa.jpg", "copia/playa.jpg"]
    );
    assert_eq!(b("ano"), ["Pictures/Año nuevo"], "sin tilde y con carpetas");
    assert_eq!(b("playa ruta:pictures/c"), ["copia/playa.jpg"]);
    assert_eq!(b("tipo:video tamaño:>0,2MB"), ["Videos/boda.mkv"]);
    assert!(b("tipo:video tamaño:>1GB").is_empty());
    assert!(b("tipo:carpeta nombre:pictures").len() == 1);
    assert!(b("playa edad:>1000a").is_empty());
    assert_eq!(b("playa -ruta:pictures"), ["app/playa.jpg"]);
    assert!(b("").is_empty() && b("tipo:nada").is_empty());
    // El linaje llega hasta el testigo.
    let q = Busqueda {
        texto: "boda".into(),
        orden: Orden::Nombre,
        desc: false,
        desde: 0,
        cuantos: 1,
    };
    let h = m
        .buscar(a, &ctx, &q, Unidades::Decimales)
        .hallazgos
        .remove(0);
    assert!(
        h.linaje.len() >= 2 && *h.linaje.last().unwrap() < 100,
        "{h:?}"
    );
}

#[test]
fn solo_se_comparan_archivos_de_la_persona() {
    let (_c, an, ctx, mut m) = disco();
    let a = &an.arbol;
    let de = |m: &Modelo| -> Vec<String> {
        m.comparables(a, &ctx, 50_000)
            .into_iter()
            .map(|(i, _)| a.nombre(a.padre(i).unwrap()).to_string_lossy().into_owned())
            .collect()
    };
    let mut v = de(&m);
    v.sort();
    // Ni el logotipo del repositorio, ni la configuración, ni cachés.
    assert_eq!(v, ["Año nuevo", "Videos", "copia"]);
    let copia = a.buscar(&a.raiz().join("ana/Pictures/copia")).unwrap();
    m.ignorar(a, &[copia]);
    assert_eq!(de(&m).len(), 2);
}

#[test]
fn los_proyectos_reunen_sus_artefactos() {
    let (_c, an, _ctx, m) = disco();
    let v = m.proyectos(&an.arbol, &crate::CATALOGO);
    let nombres: Vec<&str> = v.iter().map(|p| p.vista.nombre.as_str()).collect();
    // `api` está dentro del repositorio `web`; lo oculto es de programas.
    assert_eq!(nombres, ["web", "suelto"]);
    let w = &v[0].vista;
    let lugares: Vec<String> = w
        .artefactos
        .iter()
        .map(|x| x.lugar.replace('\\', "/"))
        .collect();
    assert_eq!(lugares, ["api/target", "node_modules"]);
    assert_eq!(
        (w.artefactos[0].coste, w.artefactos[1].coste),
        (Coste::Trabajo, Coste::Descarga)
    );
    assert!(w.propio >= 60_000 && w.propio < 150_000, "{}", w.propio);
}

#[test]
fn lo_ignorado_no_se_sugiere() {
    let (_c, an, ctx, mut m) = disco();
    let a = &an.arbol;
    let r = m.reunir_para(a, &crate::CATALOGO, 1 << 40);
    assert!(r.reunido < r.objetivo && r.personal > 0);
    let hay = |r: &Reunion, s: &str| r.elegidos.iter().any(|e| e.ruta.ends_with(s));
    assert!(hay(&r, "target"), "{r:?}");
    assert!(
        r.elegidos
            .iter()
            .all(|e| e.capa.veredicto <= Veredicto::Regenerable)
    );
    let i = a.buscar(&a.raiz().join("ana/suelto")).unwrap();
    m.ignorar(a, &[i]);
    let r = m.reunir_para(a, &crate::CATALOGO, 1 << 40);
    assert!(!r.elegidos.iter().any(|e| e.ruta.contains("suelto")));
    let t = a.buscar(&a.raiz().join("ana/suelto/target")).unwrap();
    assert!(m.de_nodo(a, &ctx, t).unwrap().ignorada);
    // Tampoco lo que contiene algo ignorado.
    let dentro = a.buscar(&a.raiz().join("ana/web/node_modules/a")).unwrap();
    m.ignorar(a, &[dentro]);
    assert!(!hay(
        &m.reunir_para(a, &crate::CATALOGO, 1 << 40),
        "node_modules"
    ));
}
