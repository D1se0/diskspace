//! Pruebas sobre carpetas temporales creadas por la propia prueba.
#![allow(clippy::unwrap_used)] // las funciones de apoyo no llevan `#[test]`

use diskspace_pruebas::Caja;
use diskspace_scan::{Analisis, Control, Opciones, RAIZ, analizar, marca, reanalizar};
use proptest::prelude::*;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

fn ver(ruta: &Path) -> Analisis {
    analizar(
        ruta,
        &Opciones::default(),
        &Control::default(),
        &mut |_, _| {},
    )
    .unwrap()
}

fn nodo(a: &Analisis, r: &str) -> u32 {
    a.arbol.buscar(&a.arbol.raiz().join(r)).unwrap()
}

#[test]
fn suma_carpetas_y_archivos() {
    let c = Caja::nueva().unwrap();
    c.archivo("a/b/uno.bin", 10_000).unwrap();
    c.archivo("a/dos.bin", 5_000).unwrap();
    c.archivo("tres.bin", 0).unwrap();
    c.carpeta("vacia").unwrap();
    let a = ver(c.ruta());
    let t = a.arbol.ver(RAIZ).total;
    assert_eq!((t.logico, t.archivos, t.carpetas), (15_000, 3, 3));
    assert!(t.en_disco >= 15_000 && t.recuperable == t.en_disco);
    assert_eq!(a.arbol.ver(nodo(&a, "a")).total.logico, 15_000);
    assert!(a.problemas.is_empty() && !a.cancelado);
}

#[test]
fn un_enlace_duro_cuenta_una_vez_y_solo_se_libera_con_todos_sus_nombres() {
    let c = Caja::nueva().unwrap();
    c.archivo("x/original.bin", 1 << 20).unwrap();
    c.carpeta("y").unwrap();
    c.enlace_duro("x/original.bin", "x/copia.bin").unwrap();
    c.enlace_duro("x/original.bin", "y/otra.bin").unwrap();
    let a = ver(c.ruta());
    let total = |r: &str| a.arbol.ver(nodo(&a, r)).total;
    assert_eq!(a.arbol.ver(RAIZ).total.logico, 1 << 20);
    assert!(total("x").recuperable < 1 << 20, "queda un nombre en «y»");
    assert!(total("y").recuperable < 1 << 20);
    assert_eq!(total("x/copia.bin").recuperable, 0);
    assert!(a.arbol.ver(RAIZ).total.recuperable >= 1 << 20);
}

#[test]
fn un_nombre_fuera_de_lo_analizado_impide_prometer_espacio() {
    let c = Caja::nueva().unwrap();
    c.archivo("dentro/a.bin", 1 << 20).unwrap();
    c.enlace_duro("dentro/a.bin", "fuera.bin").unwrap();
    let a = ver(&c.ruta().join("dentro"));
    let t = a.arbol.ver(RAIZ).total;
    assert!(t.en_disco >= 1 << 20 && t.recuperable < 1 << 20);
}

#[cfg(unix)]
#[test]
fn un_archivo_disperso_no_ocupa_lo_que_dice() {
    let c = Caja::nueva().unwrap();
    c.disperso("disco.img", 10 << 30).unwrap();
    let t = ver(c.ruta()).arbol.ver(RAIZ).total;
    assert_eq!(t.logico, 10 << 30);
    assert!(t.en_disco < 1 << 20);
}

#[test]
fn no_sigue_enlaces_ni_entra_en_ciclos() {
    let c = Caja::nueva().unwrap();
    c.archivo("datos/a.bin", 4_000).unwrap();
    if c.enlace_simbolico(c.ruta(), "datos/bucle").is_err() {
        eprintln!("omitida: este usuario no puede crear enlaces simbólicos");
        return;
    }
    let a = ver(c.ruta());
    assert_eq!(a.arbol.ver(RAIZ).total.archivos, 2);
    assert!(a.arbol.ver(nodo(&a, "datos/bucle")).es(marca::ENLACE));
}

#[cfg(unix)]
#[test]
fn conserva_los_bytes_de_nombres_no_utf8() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    let c = Caja::nueva().unwrap();
    let nombre = OsStr::from_bytes(b"caf\xe9\n\x1b[31m");
    if c.archivo(nombre, 10).is_err() {
        eprintln!("omitida: el sistema de archivos exige UTF-8");
        return;
    }
    let a = ver(c.ruta());
    let h = a.arbol.hijos(RAIZ).next().unwrap();
    assert_eq!(&*h.nombre, nombre);
    assert!(a.arbol.ruta(h.indice).exists());
}

#[test]
fn nombres_largos_y_de_otros_alfabetos() {
    let c = Caja::nueva().unwrap();
    let largo = "l".repeat(255);
    for n in [largo.as_str(), "مرحبا", "日本語", "🪨 roca"] {
        c.archivo(n, 1).unwrap();
    }
    let a = ver(c.ruta());
    for h in a.arbol.hijos(RAIZ) {
        assert!(a.arbol.ruta(h.indice).exists());
    }
    assert_eq!(a.arbol.ver(RAIZ).total.archivos, 4);
}

#[cfg(unix)]
#[test]
fn sin_permiso_se_cuenta_y_sigue() {
    let c = Caja::nueva().unwrap();
    c.archivo("cerrada/a.bin", 10).unwrap();
    c.archivo("abierta/b.bin", 10).unwrap();
    c.permitir("cerrada", false).unwrap();
    let es_root = std::fs::read_dir(c.ruta().join("cerrada")).is_ok();
    let a = ver(c.ruta());
    c.permitir("cerrada", true).unwrap();
    if es_root {
        eprintln!("omitida: root puede leerlo todo");
        return;
    }
    assert_eq!(a.problemas.len(), 1);
    assert_eq!(a.problemas[0].clase, diskspace_scan::Clase::SinPermiso);
    assert!(a.arbol.ver(nodo(&a, "cerrada")).es(marca::INCOMPLETA));
    assert_eq!(a.arbol.ver(nodo(&a, "abierta")).total.archivos, 1);
}

#[test]
fn reanalizar_una_rama_iguala_al_analisis_completo() {
    let c = Caja::nueva().unwrap();
    c.archivo("a/uno.bin", 9_000).unwrap();
    c.archivo("a/sub/dos.bin", 70_000).unwrap();
    c.archivo("b/tres.bin", 30_000).unwrap();
    // El nombre que se cuenta puede estar en cualquiera de las dos ramas.
    c.enlace_duro("a/uno.bin", "b/enlace.bin").unwrap();
    let mut a = ver(c.ruta());
    c.quitar("a/sub").unwrap();
    c.quitar("a/uno.bin").unwrap();
    c.archivo("a/nuevo.bin", 12_345).unwrap();
    let i = nodo(&a, "a");
    reanalizar(
        &mut a,
        i,
        &Opciones::default(),
        &Control::default(),
        &mut |_, _| {},
    )
    .unwrap();
    let b = ver(c.ruta());
    assert_eq!(a.arbol.ver(RAIZ).total, b.arbol.ver(RAIZ).total);
    for r in ["a", "b"] {
        assert_eq!(
            a.arbol.ver(nodo(&a, r)).total,
            b.arbol.ver(nodo(&b, r)).total,
            "{r}"
        );
    }
    assert!(a.arbol.buscar(&a.arbol.raiz().join("a/sub")).is_none());
}

/// Dos análisis del mismo disco reparten igual los archivos con varios nombres.
#[test]
fn los_enlaces_duros_se_reparten_siempre_igual() {
    let c = Caja::nueva().unwrap();
    let ramas: Vec<_> = (0..12)
        .map(|i| (format!("a{i}"), format!("z{i}")))
        .collect();
    for (a, z) in &ramas {
        c.archivo(format!("{a}/otro.bin"), 1_000).unwrap();
        c.archivo(format!("{z}/uno.bin"), 9_000).unwrap();
        c.enlace_duro(format!("{z}/uno.bin"), format!("{a}/dos.bin"))
            .unwrap();
    }
    for _ in 0..20 {
        let v = ver(c.ruta());
        for (a, z) in &ramas {
            assert_eq!(v.arbol.ver(nodo(&v, a)).total.logico, 10_000);
            assert_eq!(v.arbol.ver(nodo(&v, z)).total.logico, 0);
        }
    }
}

/// Quitar sin releer da lo mismo que analizar otra vez.
#[test]
fn quitar_iguala_al_analisis_completo() {
    let c = Caja::nueva().unwrap();
    c.archivo("a/uno.bin", 9_000).unwrap();
    c.archivo("a/sub/dos.bin", 70_000).unwrap();
    c.archivo("a/queda.bin", 5_000).unwrap();
    c.archivo("b/tres.bin", 30_000).unwrap();
    c.enlace_duro("a/uno.bin", "b/enlace.bin").unwrap();
    c.enlace_duro("a/sub/dos.bin", "b/otro.bin").unwrap();
    let mut a = ver(c.ruta());
    let mut antes = a.arbol.cuantos(nodo(&a, "a"));
    for r in ["a/sub", "a/uno.bin", "b/enlace.bin", "b"] {
        c.quitar(r).unwrap();
        let i = nodo(&a, r);
        diskspace_scan::quitar(&mut a, &[i, i]);
        let b = ver(c.ruta());
        for r in ["", "a"] {
            let mut x = a.arbol.ver(nodo(&a, r)).total;
            let mut y = b.arbol.ver(nodo(&b, r)).total;
            // Una carpeta puede encoger por dentro; aquí solo cuentan los archivos.
            (x.en_disco, y.en_disco) = (0, 0);
            (x.recuperable, y.recuperable) = (0, 0);
            assert_eq!(x, y, "{r}");
        }
        assert!(a.arbol.buscar(&a.arbol.raiz().join(r)).is_none());
        antes -= u32::from(r.starts_with("a/"));
        assert_eq!(a.arbol.cuantos(nodo(&a, "a")), antes);
    }
    assert_eq!(a.arbol.hijos(nodo(&a, "a")).count(), 1);
}

/// Lo que vuelve a su sitio recupera sus cifras y sus nodos.
#[test]
fn revivir_deshace_quitar() {
    let c = Caja::nueva().unwrap();
    c.archivo("a/sub/x/dos.bin", 70_000).unwrap();
    c.archivo("a/sub/tres.bin", 9_000).unwrap();
    c.archivo("a/uno.bin", 1_000).unwrap();
    c.enlace_duro("a/uno.bin", "otro.bin").unwrap();
    let mut a = ver(c.ruta());
    let foto = |a: &Analisis| (a.arbol.ver(RAIZ).total, a.arbol.cuantos(nodo(a, "a")));
    let (antes, sub, x) = (foto(&a), nodo(&a, "a/sub"), nodo(&a, "a/sub/x"));
    // Lo que ya faltaba dentro no vuelve con el resto.
    let dentro = diskspace_scan::quitar(&mut a, &[x]);
    let sin_x = foto(&a);
    let fuera = diskspace_scan::quitar(&mut a, &[sub]);
    assert!(
        !diskspace_scan::revivir(&mut a, &dentro[0]),
        "su carpeta no está"
    );
    assert!(diskspace_scan::revivir(&mut a, &fuera[0]));
    assert_eq!(foto(&a), sin_x);
    assert!(diskspace_scan::revivir(&mut a, &dentro[0]));
    assert_eq!(foto(&a), antes);
    assert_eq!(nodo(&a, "a/sub"), sub);
    let q = diskspace_scan::quitar(&mut a, &[sub]);
    let i = nodo(&a, "a");
    reanalizar(
        &mut a,
        i,
        &Opciones::default(),
        &Control::default(),
        &mut |_, _| {},
    )
    .unwrap();
    assert!(!diskspace_scan::revivir(&mut a, &q[0]), "ya se ha releído");
    assert_eq!(foto(&a), antes);
    let (sub, x) = (nodo(&a, "a/sub"), nodo(&a, "a/sub/x"));
    let fuera = diskspace_scan::quitar(&mut a, &[x, sub]);
    assert!(!diskspace_scan::revivir(&mut a, &fuera[0]));
    assert!(diskspace_scan::revivir(&mut a, &fuera[1]));
    assert!(diskspace_scan::revivir(&mut a, &fuera[0]));
    let dentro = [fuera[0].clone()];
    assert!(!diskspace_scan::revivir(&mut a, &dentro[0]), "ya está");
    // Con varios nombres hay que releer.
    let i = nodo(&a, "a/uno.bin");
    let q = diskspace_scan::quitar(&mut a, &[i]);
    assert!(!diskspace_scan::revivir(&mut a, &q[0]));
}

#[test]
fn cancelar_y_pausar_responden_a_tiempo() {
    let c = Caja::nueva().unwrap();
    let d = c.ruta().join("muchos");
    diskspace_pruebas::sintetico(&d, 20_000).unwrap();
    let control = Control::default();
    control.pausar(true);
    std::thread::scope(|s| {
        let h = s.spawn(|| analizar(&d, &Opciones::default(), &control, &mut |_, _| {}).unwrap());
        std::thread::sleep(Duration::from_millis(150));
        assert!(!h.is_finished(), "en pausa no debe terminar");
        let t = Instant::now();
        control.cancelar();
        let a = h.join().unwrap();
        assert!(
            t.elapsed() < Duration::from_millis(300),
            "{:?}",
            t.elapsed()
        );
        assert!(a.cancelado && a.diferencia().is_none());
        assert!(a.arbol.ver(RAIZ).es(marca::INCOMPLETA));
    });
    let control = Control::default();
    control.pausar(true);
    std::thread::scope(|s| {
        let h = s.spawn(|| analizar(&d, &Opciones::default(), &control, &mut |_, _| {}).unwrap());
        std::thread::sleep(Duration::from_millis(50));
        control.pausar(false);
        assert_eq!(h.join().unwrap().arbol.ver(RAIZ).total.archivos, 20_000);
    });
}

#[test]
fn una_ruta_imposible_da_un_error_claro() {
    let c = Caja::nueva().unwrap();
    let f = c.archivo("a.bin", 1).unwrap();
    let r = |p: &Path| analizar(p, &Opciones::default(), &Control::default(), &mut |_, _| {});
    assert!(matches!(r(&f), Err(diskspace_scan::Error::NoEsCarpeta)));
    assert!(matches!(
        r(&c.ruta().join("nada")),
        Err(diskspace_scan::Error::Abrir(_))
    ));
}

#[cfg(unix)]
#[test]
fn coincide_con_du() {
    let c = Caja::nueva().unwrap();
    let d = c.ruta().join("s");
    diskspace_pruebas::sintetico(&d, 3_000).unwrap();
    c.enlace_duro("s/zona-0/proyecto-0/modulo-0/archivo-0.dat", "s/otro.dat")
        .unwrap();
    c.disperso("s/hueco.img", 1 << 30).unwrap();
    // -k existe en GNU, BSD y macOS.
    let s = diskspace_pruebas::ejecutar("du", &["-skx".as_ref(), d.as_os_str()]).unwrap();
    let kb: u64 = String::from_utf8_lossy(&s.stdout)
        .split_whitespace()
        .next()
        .unwrap()
        .parse()
        .unwrap();
    assert_eq!(ver(&d).arbol.ver(RAIZ).total.en_disco.div_ceil(1024), kb);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(40))]

    /// Compara lo recuperable con un modelo por fuerza bruta: un archivo se
    /// libera al borrar una carpeta solo si todos sus nombres están dentro.
    #[test]
    fn recuperable_igual_que_el_modelo(
        archivos in prop::collection::vec((0usize..9, 1usize..40_000, prop::collection::vec(0usize..9, 0..4)), 1..12)
    ) {
        const D: [&str; 9] = ["a", "a/b", "a/b/c", "a/d", "e", "e/f", "e/f/g", "h", "h/i"];
        let c = Caja::nueva().unwrap();
        for d in D { c.carpeta(d).unwrap(); }
        let mut nombres: Vec<Vec<PathBuf>> = Vec::new();
        for (n, (d, tam, enlaces)) in archivos.iter().enumerate() {
            let base = format!("{}/f{n}", D[*d]);
            c.archivo(&base, *tam).unwrap();
            let mut v = vec![PathBuf::from(&base)];
            for (k, e) in enlaces.iter().enumerate() {
                let r = format!("{}/f{n}-{k}", D[*e]);
                c.enlace_duro(&base, &r).unwrap();
                v.push(r.into());
            }
            nombres.push(v);
        }
        let a = ver(c.ruta());
        // Peso real de cada archivo, tomado del único nombre que lo cuenta.
        let pesos: BTreeMap<usize, u64> = nombres.iter().enumerate().map(|(i, v)| {
            (i, v.iter().map(|r| a.arbol.ver(nodo(&a, &r.to_string_lossy())).total.en_disco).sum())
        }).collect();
        for d in D {
            let propias: u64 = D.iter().filter(|x| Path::new(x).starts_with(d)).map(|x| {
                let i = nodo(&a, x);
                a.arbol.ver(i).total.en_disco - a.arbol.hijos(i).map(|h| h.total.en_disco).sum::<u64>()
            }).sum();
            let esperado: u64 = nombres.iter().enumerate()
                .filter(|(_, v)| v.iter().all(|r| r.starts_with(d)))
                .map(|(i, _)| pesos[&i]).sum();
            prop_assert_eq!(a.arbol.ver(nodo(&a, d)).total.recuperable, esperado + propias, "{}", d);
        }
    }
}
