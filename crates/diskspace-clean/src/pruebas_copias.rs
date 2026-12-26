//! De un grupo de copias siempre queda una, pase lo que pase entre medias.

use super::*;

fn copia(ruta: &Path, testigos: &[PathBuf]) -> Candidato {
    Candidato {
        categoria: diskspace_core::Categoria::Duplicados,
        testigos: testigos.to_vec(),
        ..candidato(ruta, Veredicto::DecideTu)
    }
}

/// Prepara, deja que cambie el disco y ejecuta.
fn ejecutar(t: &mut Taller, c: Vec<Candidato>, antes: impl FnOnce()) -> Operacion {
    let plan = t.planificar(c).unwrap();
    antes();
    let ids: Vec<u32> = plan.elementos.iter().map(|e| e.id).collect();
    t.ejecutar(plan.id, Modo::Papelera, &ids, &NO, &mut nada)
        .unwrap()
}

#[test]
fn se_retira_una_copia_y_se_conserva_la_otra() {
    let b = Banco::nuevo();
    let mut t = b.taller();
    let (a, c) = (b.archivo("a.jpg", "foto"), b.archivo("d/a.jpg", "foto"));
    let o = ejecutar(&mut t, vec![copia(&a, std::slice::from_ref(&c))], || ());
    assert_eq!(o.elementos[0].estado, E::EnPapelera, "{o:?}");
    assert!(!a.exists() && c.exists());

    // Si después desaparece la conservada, ya no se vacía: era la última.
    let id = o.elementos[0].id;
    fs::remove_file(&c).unwrap();
    let v = t.vaciar(&[id], &NO, &mut nada).unwrap();
    assert_eq!(
        (v[0].elementos[0].estado, v[0].elementos[0].motivo),
        (E::EnPapelera, Some(M::SinCopia))
    );
    t.restaurar(&[id], false, &NO, &mut nada).unwrap();
    assert_eq!(fs::read_to_string(&a).unwrap(), "foto");
}

#[test]
fn no_se_pueden_elegir_todas() {
    let b = Banco::nuevo();
    let mut t = b.taller();
    let v: Vec<PathBuf> = ["a", "b", "c/x"].map(|n| b.archivo(n, "igual")).into();
    let otras = |i: usize| -> Vec<PathBuf> { v.iter().filter(|x| **x != v[i]).cloned().collect() };
    let todas: Vec<_> = (0..3).map(|i| copia(&v[i], &otras(i))).collect();
    let p = t.planificar(todas).unwrap();
    assert!(p.elementos.iter().all(|e| e.motivo == Some(M::SinCopia)));
    // Tampoco llevándose la carpeta donde está la que quedaría.
    let c = vec![
        copia(&v[0], &v[2..]),
        candidato(v[2].parent().unwrap(), Veredicto::DecideTu),
    ];
    let o = ejecutar(&mut t, c, || ());
    assert!(v[0].exists() && !v[2].exists(), "{o:?}");
    // Ni diciendo que es una copia sin decir de qué.
    let p = t.planificar(vec![copia(&v[0], &[])]).unwrap();
    assert_eq!(p.elementos[0].motivo, Some(M::SinCopia));
}

#[test]
fn un_testigo_falso_no_vale() {
    let b = Banco::nuevo();
    let mut t = b.taller();
    let a = b.archivo("a", "igual");
    fs::hard_link(&a, b.casa.join("mismo")).unwrap();
    let enlace = b.casa.join("enlace");
    #[cfg(unix)]
    std::os::unix::fs::symlink(&a, &enlace).unwrap();
    let malos = [
        b.casa.join("mismo"),
        enlace,
        b.archivo("otro", "igua1"),
        b.casa.join("no-existe"),
        a.clone(),
    ];
    // Sin `a` entre los testigos, que ya lo descartaría el plan.
    let o = ejecutar(&mut t, vec![copia(&a, &malos)], || ());
    assert_eq!(o.elementos[0].motivo, Some(M::SinCopia), "{o:?}");
    assert!(a.exists());
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]
    /// Se elija lo que se elija y cambie lo que cambie después de revisar,
    /// limpiar no se lleva nunca la última copia.
    #[test]
    fn siempre_queda_una_copia(
        elegidas in prop::collection::vec(any::<bool>(), 2..6),
        cambios in prop::collection::vec(0u8..4, 6),
    ) {
        let b = Banco::nuevo();
        let mut t = b.taller();
        let v: Vec<PathBuf> = (0..elegidas.len())
            .map(|i| b.archivo(&format!("d{i}/f"), "contenido"))
            .collect();
        let de = |si: bool| -> Vec<PathBuf> {
            v.iter().zip(&elegidas).filter(|x| *x.1 == si).map(|x| x.0.clone()).collect()
        };
        let quedan = de(false);
        let c: Vec<_> = de(true).iter().map(|p| copia(p, &quedan)).collect();
        prop_assume!(!c.is_empty());
        let intactas = || {
            v.iter().filter(|p| fs::read_to_string(p).is_ok_and(|s| s == "contenido")).count()
        };
        let mut habia = 0;
        ejecutar(&mut t, c, || {
            for (p, x) in v.iter().zip(&cambios) {
                match x {
                    0 => fs::remove_file(p).unwrap(),
                    1 => escribir(p, "CONTENIDO"),
                    _ => {}
                }
            }
            habia = intactas();
        });
        prop_assert_eq!(intactas() > 0, habia > 0);
    }
}
