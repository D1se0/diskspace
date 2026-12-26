//! La terminal, tal como la usa una persona o un script.
#![allow(clippy::unwrap_used)] // las funciones de apoyo no llevan `#[test]`

use diskspace_pruebas::{Caja, ejecutar};
use std::ffi::OsStr;

/// `DISKSPACE_BIN` permite probar en un equipo distinto del que compila.
fn binario() -> String {
    std::env::var("DISKSPACE_BIN").unwrap_or_else(|_| env!("CARGO_BIN_EXE_diskspace").into())
}

fn correr(args: &[&OsStr]) -> (Option<i32>, String, String) {
    let s = ejecutar(&binario(), args).unwrap();
    (
        s.status.code(),
        String::from_utf8(s.stdout).unwrap(),
        String::from_utf8(s.stderr).unwrap(),
    )
}

#[test]
fn json_completo_y_estable() {
    let c = Caja::nueva().unwrap();
    c.archivo("grande/a.bin", 50_000).unwrap();
    c.archivo("b.bin", 100).unwrap();
    let (codigo, salida, error) =
        correr(&["scan".as_ref(), "--json".as_ref(), c.ruta().as_os_str()]);
    assert_eq!((codigo, error.as_str()), (Some(0), ""));
    let j: serde_json::Value = serde_json::from_str(&salida).unwrap();
    assert_eq!(j["raiz"]["logico"], 50_100);
    assert_eq!(j["raiz"]["hijos"][0]["nombre"], "grande");
    assert_eq!(j["raiz"]["hijos"][0]["hijos"][0]["nombre"], "a.bin");
    assert_eq!(j["problemas"]["total"], 0);
}

#[test]
fn el_resto_no_desaparece() {
    let c = Caja::nueva().unwrap();
    for i in 0..5 {
        c.archivo(format!("f{i}"), 10).unwrap();
    }
    let (_, salida, _) = correr(&[
        "scan".as_ref(),
        "--maximo".as_ref(),
        "2".as_ref(),
        c.ruta().as_os_str(),
    ]);
    assert!(salida.contains("y 3 más"), "{salida}");
}

#[cfg(unix)]
#[test]
fn un_nombre_hostil_no_llega_a_la_terminal() {
    let c = Caja::nueva().unwrap();
    c.archivo("\u{1b}[2Jhola", 10).unwrap();
    let (_, salida, _) = correr(&["scan".as_ref(), c.ruta().as_os_str()]);
    assert!(!salida.contains('\u{1b}') && salida.contains("\\u{1B}[2Jhola"));
}

#[test]
fn una_ruta_que_no_existe_falla_con_codigo_2() {
    let (codigo, salida, error) = correr(&["scan".as_ref(), "no-existe-xyz".as_ref()]);
    assert_eq!((codigo, salida.as_str()), (Some(2), ""));
    assert!(error.contains("no-existe-xyz"));
}

/// Plan, simulación, papelera, restauración y vaciado, con una casa de mentira.
#[cfg(target_os = "linux")]
#[test]
fn el_ciclo_de_limpieza_simula_por_defecto() {
    let c = Caja::nueva().unwrap();
    c.archivo("cosas/uno.bin", 50_000).unwrap();
    c.archivo("cosas/dos.bin", 20_000).unwrap();
    c.archivo("cosas/.ssh/id_ed25519", 400).unwrap();
    let casa = c.ruta().canonicalize().unwrap();
    let correr = |args: &[&str]| {
        let entorno = [
            ("HOME", &*casa),
            ("XDG_DATA_HOME", &*casa.join("datos")),
            ("DISKSPACE_DATOS", &*casa.join("registro")),
        ];
        let s = diskspace_pruebas::ejecutar_en(&binario(), args, &casa, &entorno).unwrap();
        (
            s.status.code(),
            String::from_utf8(s.stdout).unwrap() + &String::from_utf8(s.stderr).unwrap(),
        )
    };
    let uno = casa.join("cosas/uno.bin");
    let papelera = casa.join("datos/Trash/files/uno.bin");

    let (codigo, t) = correr(&["plan", "cosas/uno.bin", "cosas/dos.bin"]);
    assert_eq!(codigo, Some(0), "{t}");
    assert!(
        t.contains("Simulación") && t.contains("diskspace apply 1 --confirmar"),
        "{t}"
    );
    assert_eq!(correr(&["apply", "1"]).0, Some(0));
    assert!(uno.exists(), "sin --confirmar no cambia nada");

    let (codigo, t) = correr(&["apply", "1", "--confirmar"]);
    assert_eq!(codigo, Some(0), "{t}");
    assert!(
        t.contains("Movido a la papelera") && t.contains("Se liberará al vaciarla"),
        "{t}"
    );
    assert!(!uno.exists() && papelera.exists());
    assert_eq!(correr(&["apply", "1", "--confirmar"]).0, Some(2));

    // Al restaurar no se pisa lo que haya ahora en su sitio.
    c.archivo("cosas/uno.bin", 5).unwrap();
    let (codigo, t) = correr(&["restaurar", "1"]);
    assert_eq!(codigo, Some(1), "{t}");
    assert!(t.contains("--otro-nombre"), "{t}");
    assert_eq!(correr(&["restaurar", "1", "--otro-nombre"]).0, Some(0));
    assert_eq!(uno.metadata().unwrap().len(), 5);
    assert_eq!(correr(&["restaurar", "1"]).0, Some(2));

    // Vaciar también simula.
    assert_eq!(correr(&["plan", "cosas/dos.bin"]).0, Some(0));
    assert_eq!(correr(&["apply", "2", "--confirmar"]).0, Some(0));
    let dos = casa.join("datos/Trash/files/dos.bin");
    assert!(correr(&["vaciar", "2"]).1.contains("Simulación") && dos.exists());
    assert_eq!(correr(&["vaciar", "2", "--confirmar"]).0, Some(0));
    assert!(!dos.exists());

    // Una clave no entra en ningún plan ejecutable.
    let (_, t) = correr(&["plan", "cosas/.ssh/id_ed25519"]);
    assert!(!t.contains("--confirmar") && t.contains("protegid"), "{t}");
    let (_, t) = correr(&["historial", "--json"]);
    let j: serde_json::Value = serde_json::from_str(&t).unwrap();
    assert_eq!(j["operaciones"].as_array().unwrap().len(), 2);
}

/// Lo de la fase 5, con otra casa de mentira.
#[cfg(target_os = "linux")]
#[test]
fn propuesta_busqueda_duplicados_y_comparacion() {
    let c = Caja::nueva().unwrap();
    let mb = 1 << 20;
    c.archivo("fotos/playa.jpg", 2 * mb).unwrap();
    c.archivo("Downloads/playa (1).jpg", 2 * mb).unwrap();
    c.archivo(".cache/pip/x.whl", 3 * mb).unwrap();
    c.envejecer(".cache/pip/x.whl", 60).unwrap();
    let casa = c.ruta().canonicalize().unwrap();
    let correr = |args: &[&str]| {
        let entorno = [
            ("HOME", &*casa),
            ("XDG_DATA_HOME", &*casa.join("datos")),
            ("DISKSPACE_DATOS", &*casa.join("registro")),
        ];
        let s = diskspace_pruebas::ejecutar_en(&binario(), args, &casa, &entorno).unwrap();
        (
            s.status.code(),
            String::from_utf8(s.stdout).unwrap() + &String::from_utf8(s.stderr).unwrap(),
        )
    };
    // Pedir más de lo que hay se dice, con otro código de salida.
    let (codigo, t) = correr(&["plan", "--free", "20GB"]);
    assert_eq!(codigo, Some(1), "{t}");
    assert!(t.contains("no llego sin tocar"), "{t}");
    assert_eq!(correr(&["plan", "--free", "mucho"]).0, Some(2));
    let (codigo, t) = correr(&["plan", "--free", "1MB", "--json"]);
    let j: serde_json::Value = serde_json::from_str(&t).unwrap();
    assert_eq!(codigo, Some(0), "{t}");
    assert!(
        j["propuesta"]["elegidos"][0]["ruta"]
            .as_str()
            .unwrap()
            .ends_with("pip")
    );
    assert_eq!(j["plan"]["elementos"].as_array().unwrap().len(), 1);

    let (_, t) = correr(&[
        "buscar",
        "tipo:foto tamaño:>1MB -ruta:fotos color:rojo",
        "--maximo",
        "5",
    ]);
    assert!(
        t.contains("playa (1).jpg") && !t.contains("fotos/playa"),
        "{t}"
    );
    assert!(t.contains("No entiendo «color:rojo»"), "{t}");

    let (_, t) = correr(&["duplicados"]);
    assert!(t.contains("se queda") && t.contains("1 grupos"), "{t}");
    let (codigo, t) = correr(&["duplicados", "--plan", "--json"]);
    let j: serde_json::Value = serde_json::from_str(&t).unwrap();
    assert_eq!(codigo, Some(0));
    let n = j["plan"]["id"].to_string();
    // El plan recuerda qué copia se queda aunque lo ejecute otro proceso.
    c.quitar("fotos/playa.jpg").unwrap();
    let (codigo, t) = correr(&["apply", &n, "--confirmar"]);
    assert_eq!(codigo, Some(1), "{t}");
    assert!(t.contains("otra copia idéntica"), "{t}");
    assert!(casa.join("Downloads/playa (1).jpg").exists());

    assert!(correr(&["crecido"]).1.contains("primer análisis"));
    c.archivo("nuevo/a.bin", 5 * mb).unwrap();
    let (_, t) = correr(&["crecido"]);
    assert!(t.contains("nuevo") && t.contains('+'), "{t}");

    assert_eq!(correr(&["ignorar", ".cache/pip"]).0, Some(0));
    assert!(correr(&["ignorados"]).1.contains("pip"));
    let (_, t) = correr(&["plan", "--free", "1MB"]);
    assert!(!t.contains("pip"), "{t}");
    assert!(
        correr(&["ignorados", "--quitar", "1"])
            .1
            .contains("No hay nada")
    );

    let (codigo, t) = correr(&["informe", "--ocultar-rutas"]);
    assert_eq!(codigo, Some(0));
    assert!(
        t.starts_with("<!doctype html>") && !t.contains("playa"),
        "{t}"
    );
    assert!(
        correr(&["proyectos"])
            .1
            .contains("No he encontrado proyectos")
    );
}
