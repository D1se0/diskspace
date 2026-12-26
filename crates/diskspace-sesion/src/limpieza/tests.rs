use super::*;
use diskspace_classify::{Contexto, So};
use diskspace_core::{Capa, Consulta, EstadoElemento as E, MotivoLimpieza, Orden};
use diskspace_pruebas::Caja;

pub(crate) fn sesion(raiz: &Path) -> Sesion {
    let r = raiz.to_owned();
    Sesion::con(
        Contexto::habitual(So::actual(), &raiz.join("ana").to_string_lossy()),
        Box::new(move |c| {
            #[cfg(target_os = "linux")]
            let p = diskspace_clean::papelera_en(&r.join("ana/.local/share/Trash"));
            #[cfg(windows)]
            let p = diskspace_clean::papelera_del_sistema(&c);
            Taller::con(&r.join("datos"), c, p, Box::new(|_| ()))
        }),
    )
}

fn capas(s: &Sesion, id: u32) -> Vec<Capa> {
    let q = Consulta {
        orden: Orden::EnDisco,
        desc: true,
        desde: 0,
        cuantos: 1000,
        veredicto: None,
    };
    s.hijos(id, &q).capas
}

/// Todas las capas a cualquier profundidad, sin lo que cambia al releer.
fn todas(s: &Sesion) -> Vec<Capa> {
    let mut v = Vec::new();
    let mut p = vec![0];
    while let Some(i) = p.pop() {
        for mut c in capas(s, i) {
            p.push(c.id);
            (c.id, c.padre, c.fecha) = (0, None, 0);
            v.push(c);
        }
    }
    v.sort_by(|a, b| {
        (&a.nombre.es, a.logico, a.elementos).cmp(&(&b.nombre.es, b.logico, b.elementos))
    });
    v
}

/// Elegir una carpeta con partes separadas mueve solo lo que esa capa enseña,
/// y el análisis queda igual que si se repitiera entero.
#[test]
fn retirar_y_deshacer_actualiza_el_analisis() {
    let c = Caja::nueva().unwrap();
    for (r, n) in [
        ("ana/Downloads/video.mkv", 50_000),
        ("ana/Downloads/carta.pdf", 9_000),
        ("ana/Downloads/viejo.iso", 70_000),
        ("ana/Downloads/otro.iso", 40_000),
        ("ana/proyecto/node_modules/x/index.js", 20_000),
        ("ana/proyecto/package.json", 10),
        ("ana/proyecto/package-lock.json", 10),
        ("ana/proyecto/src/a.js", 3_000),
        ("ana/.local/share/Trash/files/antes.txt", 10),
        ("ana/.local/share/Trash/info/antes.txt.trashinfo", 10),
    ] {
        c.archivo(r, n).unwrap();
    }
    let raiz = c.ruta().canonicalize().unwrap();
    let s = sesion(&raiz);
    let casa = raiz.join("ana");
    s.analizar(&casa, &mut |_| {}).unwrap();
    let antes = todas(&s);
    let id = |r: &str| s.explicar(&casa.join(r)).unwrap().0.id;

    let (proyecto, src) = (id("proyecto"), id("proyecto/src"));

    // El proyecto no se mueve: se retira lo que muestra, sin sus dependencias.
    let p = s
        .planificar(&[id("Downloads/carta.pdf"), id("proyecto")])
        .unwrap();
    let hay = |n: &str| p.elementos.iter().any(|e| e.ruta.ends_with(n));
    assert!(hay("carta.pdf") && hay("src"), "{p:?}");
    assert!(!hay("node_modules") && !hay("proyecto"), "{p:?}");
    assert!(p.elementos.iter().all(|e| e.motivo.is_none()), "{p:?}");
    let ids: Vec<u32> = p.elementos.iter().map(|e| e.id).collect();
    let mut avisos = 0;
    let o = s
        .ejecutar(p.id, ModoLimpieza::Papelera, &ids, false, &mut |_| {
            avisos += 1
        })
        .unwrap();
    assert_eq!(avisos, ids.len());
    assert!(
        o.elementos.iter().all(|e| e.estado == E::EnPapelera),
        "{o:?}"
    );
    assert!(casa.join("Downloads/video.mkv").exists());
    assert!(casa.join("proyecto/node_modules/x/index.js").exists());
    assert!(!casa.join("proyecto/src").exists());
    let nueva = sesion(&raiz);
    nueva.analizar(&casa, &mut |_| {}).unwrap();
    assert_eq!(todas(&s), todas(&nueva));

    // Deshacer lo deja como al principio, con una papelera vacía de más.
    let otra = id("Downloads/video.mkv");
    s.restaurar(&ids, false, &mut |_| {}).unwrap();
    // Los identificadores no cambian, tampoco los de lo que ha vuelto.
    assert_eq!(
        (
            id("Downloads/video.mkv"),
            id("proyecto"),
            id("proyecto/src")
        ),
        (otra, proyecto, src)
    );
    nueva.analizar(&casa, &mut |_| {}).unwrap();
    assert_eq!(todas(&s), todas(&nueva));
    let sin = |v: Vec<Capa>| -> Vec<(String, u64)> {
        v.into_iter()
            .filter(|c| c.elementos > 0)
            .map(|c| (c.nombre.es, c.logico))
            .collect()
    };
    assert_eq!(sin(todas(&s)), sin(antes));
    assert_eq!(s.historial().unwrap().len(), 1);

    // La carpeta Descargas entera: se vacía, pero sigue existiendo.
    let otros = id("Downloads/video.mkv");
    let p = s.planificar(&[id("Downloads"), otros]).unwrap();
    assert!(!p.elementos.iter().any(|e| e.ruta.ends_with("Downloads")));

    // Un grupo son todos sus miembros, y vaciar libera espacio.
    let grupo = capas(&s, 0)
        .into_iter()
        .find(|c| c.nombre.es.contains("instaladores"))
        .unwrap();
    let p = s.planificar(&[grupo.id]).unwrap();
    assert_eq!(p.elementos.len(), 2);
    let ids: Vec<u32> = p.elementos.iter().map(|e| e.id).collect();
    s.ejecutar(p.id, ModoLimpieza::Papelera, &ids, false, &mut |_| {})
        .unwrap();
    let o = s.vaciar(&ids, &mut |_| {}).unwrap();
    assert!(o[0].elementos.iter().all(|e| e.estado == E::Borrado));
    nueva.analizar(&casa, &mut |_| {}).unwrap();
    assert_eq!(todas(&s), todas(&nueva));
    assert!(s.planificar(&[]).is_err() && s.planificar(&[u32::MAX]).is_err());
}

/// La persona quita un bloqueo por dependencias: se puede retirar, y sigue así
/// después de otra operación. Con un programa dentro, primero hay que cerrarlo.
#[test]
fn quitar_un_bloqueo() {
    let c = Caja::nueva().unwrap();
    for r in ["package.json", "package-lock.json", "node_modules/x/i.js"] {
        c.archivo(format!("ana/web/{r}"), 3_000).unwrap();
    }
    let clave = c.archivo("ana/.ssh/id_ed25519", 100).unwrap();
    let nota = c.archivo("ana/Downloads/nota.txt", 100).unwrap();
    let raiz = c.ruta().canonicalize().unwrap();
    let s = sesion(&raiz);
    let casa = raiz.join("ana");
    s.analizar(&casa, &mut |_| {}).unwrap();
    let ver = |r: &str| s.explicar(&casa.join(r)).unwrap();
    let id = |r: &str| ver(r).0.id;
    let modulos = "web/node_modules";
    // Recién escrito: el proyecto está activo.
    assert_eq!(ver(modulos).1.veredicto, Veredicto::EnUso);
    let motivo = |r: &str| s.planificar(&[id(r)]).unwrap().elementos[0].motivo;
    assert_eq!(motivo(modulos), Some(MotivoLimpieza::EnUso));

    let abierto = casa.join(modulos).join("x/i.js");
    let hijo = diskspace_pruebas::mantener_abierto(&abierto).unwrap();
    let r = s.liberar(id(modulos), &[]).unwrap();
    assert!(!r.liberada && !r.abiertos.is_empty(), "{r:?}");
    assert!(r.abiertos.iter().all(|p| !p.cerrable), "no tiene ventana");
    assert_eq!(motivo(modulos), Some(MotivoLimpieza::EnUso));
    drop(hijo);

    assert!(s.liberar(id(modulos), &[]).unwrap().liberada);
    let f = ver(modulos).1;
    assert!(f.liberada && f.veredicto == Veredicto::DecideTu, "{f:?}");
    assert_eq!(motivo(modulos), None);
    // Lo protegido no se desbloquea nunca.
    assert_eq!(
        s.liberar(id(".ssh"), &[]).unwrap_err().motivo,
        MotivoLimpieza::Protegido
    );
    let p = s.planificar(&[id("Downloads/nota.txt")]).unwrap();
    s.ejecutar(
        p.id,
        ModoLimpieza::Papelera,
        &[p.elementos[0].id],
        false,
        &mut |_| {},
    )
    .unwrap();
    assert!(!nota.exists() && clave.exists());
    assert_eq!(ver(modulos).1.veredicto, Veredicto::DecideTu);
    // Otro análisis empieza de cero.
    s.analizar(&casa, &mut |_| {}).unwrap();
    assert_eq!(ver(modulos).1.veredicto, Veredicto::EnUso);
}
