use crate::limpieza::tests::sesion;
use diskspace_core::{EstadoElemento as E, FormatoInforme, ModoLimpieza, MotivoLimpieza as M};
use diskspace_pruebas::Caja;
use proptest::prelude::*;

const MB: usize = 1 << 20;

#[test]
fn duplicados_de_principio_a_fin() {
    let c = Caja::nueva().unwrap();
    for r in [
        "Pictures/playa.jpg",
        "Downloads/playa (1).jpg",
        "Pictures/otra/playa.jpg",
    ] {
        c.archivo(format!("ana/{r}"), 2 * MB).unwrap();
    }
    c.archivo("ana/Pictures/distinta.jpg", 2 * MB + 1).unwrap();
    let raiz = c.ruta().canonicalize().unwrap();
    let s = sesion(&raiz);
    assert!(s.buscar_copias(1, &|_| ()).is_err() && s.copias().is_none());
    s.analizar(&raiz.join("ana"), &mut |_| {}).unwrap();
    let v = s.buscar_copias(MB as u64, &|_| ()).unwrap();
    assert_eq!((v.total, v.revisados, v.grupos[0].copias.len()), (1, 3, 3));
    assert!(v.sobrante >= 4 * MB as u64);
    // La descargada y numerada no es la que se sugiere conservar.
    assert!(v.grupos[0].copias[2].ruta.contains("(1)"), "{v:?}");

    let ids: Vec<u32> = v.grupos[0].copias.iter().map(|c| c.capa.id).collect();
    let f = s.ficha(ids[0]).unwrap();
    assert!(f.evidencias.iter().any(|e| {
        e.detalle
            .as_ref()
            .is_some_and(|d| d.es.starts_with("Mismo contenido"))
    }));
    assert_eq!(s.planificar_copias(&ids).unwrap_err().motivo, M::SinCopia);
    let distinta = s
        .explicar(&raiz.join("ana/Pictures/distinta.jpg"))
        .unwrap()
        .0
        .id;
    assert!(s.planificar_copias(&[distinta]).is_err());
    assert!(s.planificar_copias(&[]).is_err());

    let p = s.planificar_copias(&ids[1..]).unwrap();
    assert!(p.elementos.iter().all(|e| e.motivo.is_none()), "{p:?}");
    let el: Vec<u32> = p.elementos.iter().map(|e| e.id).collect();
    let o = s
        .ejecutar(p.id, ModoLimpieza::Papelera, &el, false, &mut |_| {})
        .unwrap();
    assert!(
        o.elementos.iter().all(|e| e.estado == E::EnPapelera),
        "{o:?}"
    );
    assert_eq!(s.copias().unwrap().total, 0, "ya no hay nada repetido");
    // Un análisis nuevo invalida lo encontrado en el anterior.
    s.analizar(&raiz.join("ana"), &mut |_| {}).unwrap();
    assert!(s.copias().is_none());
}

/// Windows no admite `<` en un nombre; `&` también exige escaparlo.
const VIAJE: &str = if cfg!(windows) {
    "Videos/viaje &b;.mkv"
} else {
    "Videos/viaje <b>.mkv"
};

#[test]
fn compara_ignora_e_informa() {
    let c = Caja::nueva().unwrap();
    for (r, n) in [
        (VIAJE, 5 * MB),
        ("Videos/viejo.mkv", 3 * MB),
        ("web/package.json", 10),
        ("web/package-lock.json", 10),
        ("web/node_modules/x.js", 4 * MB),
    ] {
        c.archivo(format!("ana/{r}"), n).unwrap();
    }
    let raiz = c.ruta().canonicalize().unwrap();
    let casa = raiz.join("ana");
    let s = sesion(&raiz);
    assert!(s.fotos().is_err() && s.reunir(1).is_none());
    s.analizar(&casa, &mut |_| {}).unwrap();
    s.recordar();
    s.recordar();
    assert!(s.fotos().unwrap().is_empty(), "no se compara consigo mismo");

    c.quitar("ana/Videos/viejo.mkv").unwrap();
    c.archivo(format!("ana/{VIAJE}"), 9 * MB).unwrap();
    c.archivo("ana/nueva/a.bin", 6 * MB).unwrap();
    s.analizar(&casa, &mut |_| {}).unwrap();
    s.recordar();
    let f = s.fotos().unwrap();
    assert_eq!(f.len(), 1);
    let x = s.comparar(f[0].id).unwrap();
    let nombres: Vec<_> = x
        .cambios
        .iter()
        .map(|c| {
            (
                c.ruta.rsplit(['/', '\\']).next().unwrap(),
                c.diferencia.signum(),
                c.capa.is_some(),
            )
        })
        .collect();
    assert_eq!(
        nombres,
        [
            ("nueva", 1, true),
            (VIAJE.trim_start_matches("Videos/"), 1, true),
            ("viejo.mkv", -1, false)
        ]
    );
    let suma: i64 = x.cambios.iter().map(|c| c.diferencia).sum::<i64>() + x.resto;
    assert_eq!(
        suma,
        i64::try_from(x.en_disco).unwrap() - i64::try_from(x.antes.en_disco).unwrap()
    );
    assert!(s.comparar(9999).is_err());

    // El proyecto acaba de cambiar: está en uso y no se propone.
    let r = s.reunir(1 << 40).unwrap();
    assert!(r.elegidos.is_empty() && r.personal > 0, "{r:?}");
    assert_eq!(s.proyectos().len(), 1);

    let videos = s.explicar(&casa.join("Videos")).unwrap().0;
    assert!(!videos.ignorada && s.ignorar(1).is_err() && s.ignorar(u32::MAX).is_err());
    s.ignorar(videos.id).unwrap();
    assert!(s.explicar(&casa.join("Videos")).unwrap().0.ignorada);
    let i = s.ignorados().unwrap();
    // Se recuerda al volver a abrir.
    let otra = sesion(&raiz);
    otra.analizar(&casa, &mut |_| {}).unwrap();
    assert!(otra.explicar(&casa.join("Videos")).unwrap().0.ignorada);
    s.no_ignorar(i[0].id).unwrap();
    assert!(s.no_ignorar(i[0].id).is_err());
    assert!(!s.explicar(&casa.join("Videos")).unwrap().0.ignorada);

    let suelto = casa.join("nueva");
    assert_eq!(s.ruta_de(s.explicar(&suelto).unwrap().0.id), Some(suelto));
    for f in [
        FormatoInforme::Html,
        FormatoInforme::Csv,
        FormatoInforme::Json,
    ] {
        for ingles in [false, true] {
            let t = s.texto_informe(f, false, ingles).unwrap();
            assert!(t.contains("nueva") && !t.contains("<b>"), "{f:?}");
            let t = s.texto_informe(f, true, ingles).unwrap();
            for secreto in ["nueva", "viaje", "web", "ana", &*raiz.to_string_lossy()] {
                assert!(
                    !palabras(&t).any(|p| p == secreto),
                    "{f:?}: «{secreto}» en {t}"
                );
            }
        }
    }
    s.olvidar_fotos().unwrap();
    assert!(s.fotos().unwrap().is_empty());
}

fn palabras(t: &str) -> impl Iterator<Item = &str> {
    t.split(|c: char| !c.is_alphanumeric())
}

type Archivos = std::collections::BTreeMap<String, usize>;

fn archivos() -> impl Strategy<Value = Archivos> {
    prop::collection::btree_map("[ab]/[ab]/[abc]", 1usize..4 * MB, 0..7)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(24))]
    /// Los cambios más el resto dan exactamente la diferencia total.
    #[test]
    fn la_comparacion_cuadra(antes in archivos(), ahora in archivos()) {
        let mirar = |v: &Archivos| {
            let c = Caja::nueva().unwrap();
            for (r, n) in v { c.archivo(r, *n).unwrap(); }
            diskspace_scan::analizar(c.ruta(), &Default::default(), &Default::default(), &mut |_, _| {}).unwrap()
        };
        let (x, y) = (mirar(&antes), mirar(&ahora));
        let viejo = crate::comparar::retratar(&x.arbol);
        let (v, minimo, resto) = crate::comparar::comparar(&y.arbol, &viejo);
        let suma: i64 = v.iter().map(|d| d.diferencia).sum::<i64>() + resto;
        let total = |a: &diskspace_scan::Analisis| i64::try_from(a.arbol.ver(0).total.en_disco).unwrap();
        prop_assert_eq!(suma, total(&y) - total(&x));
        prop_assert!(v.iter().all(|d| d.diferencia.unsigned_abs() >= minimo));
        prop_assert!(crate::comparar::comparar(&x.arbol, &viejo).0.is_empty());
    }
}
