use super::*;
use diskspace_pruebas::Caja;
use proptest::prelude::*;

static NO: AtomicBool = AtomicBool::new(false);

fn lista(rutas: &[PathBuf]) -> Vec<Archivo> {
    rutas
        .iter()
        .zip(0..)
        .map(|(r, clave)| Archivo {
            clave,
            bytes: r.symlink_metadata().unwrap().len(),
            ruta: r.clone(),
        })
        .collect()
}

fn claves(h: &Hallado) -> Vec<Vec<u32>> {
    h.grupos.iter().map(|g| g.claves.clone()).collect()
}

#[test]
fn distingue_por_el_centro_y_ordena_por_lo_que_sobra() {
    let c = Caja::nueva().unwrap();
    let grande = vec![7u8; 400_000];
    let mut casi = grande.clone();
    casi[200_000] = 8;
    let v = [
        c.con("a", &grande).unwrap(),
        c.con("b", &casi).unwrap(),
        c.con("c", &grande).unwrap(),
        c.con("d", b"corto").unwrap(),
        c.con("e", b"corto").unwrap(),
        c.con("f", b"otros").unwrap(),
        c.con("g", b"").unwrap(),
        c.con("h", b"").unwrap(),
    ];
    let avisos = AtomicU32::new(0);
    let h = buscar(lista(&v), &NO, &|_| {
        avisos.fetch_add(1, Ordering::Relaxed);
    });
    assert_eq!(claves(&h), [vec![0, 2], vec![3, 4]]);
    assert_eq!((h.revisados, h.sin_leer, h.cancelado), (6, 0, false));
    assert!(iguales(&v[0], &v[2], &NO).unwrap());
    assert!(!iguales(&v[0], &v[1], &NO).unwrap());
    assert!(!iguales(&v[0], &v[3], &NO).unwrap());
}

#[test]
fn un_enlace_duro_no_es_una_copia() {
    let c = Caja::nueva().unwrap();
    let a = c.con("a", b"contenido").unwrap();
    c.enlace_duro("a", "b").unwrap();
    let otro = c.con("c", b"contenido").unwrap();
    let h = buscar(lista(&[a, c.ruta().join("b"), otro]), &NO, &|_| ());
    assert!(h.grupos.is_empty(), "{h:?}");
}

#[cfg(unix)]
#[test]
fn ni_enlaces_ni_lo_que_ha_cambiado() {
    let c = Caja::nueva().unwrap();
    let a = c.con("a", b"contenido").unwrap();
    let b = c.con("b", b"contenido").unwrap();
    std::os::unix::fs::symlink(&a, c.ruta().join("l")).unwrap();
    assert!(abrir_contenido(&c.ruta().join("l")).is_err());
    assert!(abrir_contenido(c.ruta()).is_err());
    let mut v = lista(&[a, b]);
    v[1].bytes = 8;
    v[0].bytes = 8;
    let h = buscar(v, &NO, &|_| ());
    assert_eq!((h.grupos.len(), h.sin_leer), (0, 2), "cambió de tamaño");
}

#[test]
fn cancelar_no_inventa_grupos() {
    let c = Caja::nueva().unwrap();
    let v = [c.con("a", b"igual").unwrap(), c.con("b", b"igual").unwrap()];
    let h = buscar(lista(&v), &AtomicBool::new(true), &|_| ());
    assert!(h.cancelado && h.grupos.is_empty());
    assert!(iguales(&v[0], &v[1], &AtomicBool::new(true)).is_err());
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]
    /// Los grupos son exactamente las clases de contenido igual.
    #[test]
    fn coincide_con_comparar_todo_con_todo(
        v in prop::collection::vec((0u8..3, prop::sample::select(vec![0usize, 1, 5, 131_072, 131_073])), 0..9)
    ) {
        let c = Caja::nueva().unwrap();
        let datos: Vec<Vec<u8>> = v.iter().map(|(b, n)| {
            let mut d = vec![1u8; *n];
            if let Some(x) = d.get_mut(n / 2) { *x = *b; }
            d
        }).collect();
        let rutas: Vec<PathBuf> = datos.iter().enumerate().map(|(i, d)| c.con(format!("f{i}"), d).unwrap()).collect();
        let h = buscar(lista(&rutas), &NO, &|_| ());
        let mut esperado: BTreeMap<&[u8], Vec<u32>> = BTreeMap::new();
        for (i, d) in datos.iter().enumerate().filter(|x| !x.1.is_empty()) {
            esperado.entry(d).or_default().push(u32::try_from(i).unwrap());
        }
        let mut esperado: Vec<_> = esperado.into_values().filter(|v| v.len() > 1).collect();
        let mut hallado = claves(&h);
        esperado.sort();
        hallado.sort();
        prop_assert_eq!(hallado, esperado);
    }
}
