use super::*;
use diskspace_core::{Textos, Veredicto};
use diskspace_pruebas::Caja;

fn uno(nombre: &str) -> Elemento {
    let t = Textos {
        es: nombre.into(),
        en: nombre.into(),
    };
    Elemento {
        id: 0,
        datos: ElementoPlan {
            id: 0,
            nombre: t.clone(),
            ruta: nombre.into(),
            veredicto: Veredicto::Listo,
            en_disco: 10,
            recuperable: 7,
            recuperable_es_maximo: false,
            archivos: 1,
            nube: false,
            categoria: diskspace_core::Categoria::Desconocido,
            si_se_borra: t.clone(),
            recuperar: t,
            herramienta: None,
            evidencias: vec![],
            motivo: None,
            detalle: None,
        },
        ruta: nombre.into(),
        identidad: Identidad {
            volumen: u64::MAX - 1,
            archivo: u128::MAX - 1,
        },
        huella: [7; 32],
        estado: EstadoElemento::Pendiente,
        motivo: None,
        detalle: None,
        lugar: None,
        info: None,
        destino: None,
        testigos: vec![],
    }
}

#[test]
fn guarda_un_plan_lo_ejecuta_y_lo_recuerda() {
    let c = Caja::nueva().unwrap();
    let d = c.ruta().join("datos");
    let (mut r, danado) = Registro::abrir(&d).unwrap();
    assert!(danado.is_none());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(d.metadata().unwrap().permissions().mode() & 0o777, 0o700);
    }
    let mut v = [uno("a"), uno("b")];
    let id = r.guardar_plan(1000, true, &mut v).unwrap();
    assert_eq!(r.operacion(id).unwrap().unwrap().elementos, v);
    assert!(
        r.historial(10).unwrap().is_empty(),
        "un plan no es historial"
    );
    assert!(
        r.empezar(id, ModoLimpieza::Papelera, &[v[1].id], 2000, Some(100))
            .unwrap()
    );
    assert!(
        !r.empezar(id, ModoLimpieza::Papelera, &[v[1].id], 2000, None)
            .unwrap(),
        "un plan solo se usa una vez"
    );
    assert_eq!(r.a_mitad().unwrap().len(), 1);
    v[1].estado = EstadoElemento::EnPapelera;
    v[1].lugar = Some("papelera/b".into());
    v[1].motivo = Some(MotivoLimpieza::Otro);
    r.anotar(&v[1]).unwrap();
    r.terminar(id, Some(150), true).unwrap();
    drop(r);

    // Otra apertura ve lo mismo.
    let (r, _) = Registro::abrir(&d).unwrap();
    assert!(r.a_mitad().unwrap().is_empty());
    let g = r.historial(10).unwrap().pop().unwrap();
    assert_eq!((g.elementos.len(), g.medido), (1, Some(50)));
    assert!(g.terminada && g.cancelada && !g.interrumpida);
    assert_eq!(r.elemento(v[1].id).unwrap().unwrap(), (id, v[1].clone()));
    assert!(r.elemento(v[0].id).unwrap().is_none());
    let o = g.vista(&|_| true);
    assert_eq!((o.en_papelera, o.borrado), (7, 0));
    assert!(o.elementos[0].restaurable);
}

/// Un registro de la fase 4, con una operación hecha, se abre sin perder nada.
#[test]
fn migra_desde_cada_version_anterior() {
    for desde in 1..MIGRACIONES.len() {
        let c = Caja::nueva().unwrap();
        let con = Connection::open(c.ruta().join("historial.db")).unwrap();
        for m in &MIGRACIONES[..desde] {
            con.execute_batch(m).unwrap();
        }
        let datos = texto(&uno("vieja").datos).unwrap();
        con.execute_batch("INSERT INTO operacion (fecha, estado, modo, instantaneas) VALUES (7, 'terminada', '\"papelera\"', 0)").unwrap();
        con.execute(
            "INSERT INTO elemento (operacion, datos, ruta, id_volumen, id_archivo, huella, estado) VALUES (1, ?1, ?2, '1', '2', ?3, '\"en-papelera\"')",
            params![datos, b"/vieja", [7u8; 32]],
        )
        .unwrap();
        con.pragma_update(None, "user_version", desde as u32)
            .unwrap();
        drop(con);
        let (mut r, danado) = Registro::abrir(c.ruta()).unwrap();
        assert!(danado.is_none());
        let g = r.historial(10).unwrap();
        assert_eq!((g.len(), g[0].fecha), (1, 7));
        assert_eq!(g[0].elementos[0].ruta, Path::new("/vieja"));
        assert_eq!(g[0].elementos[0].datos.nombre.es, "vieja");
        // Y lo nuevo funciona.
        let mut e = uno("copia");
        e.testigos = vec!["/a".into(), "/b".into()];
        let mut v = [e];
        let id = r.guardar_plan(8, false, &mut v).unwrap();
        assert_eq!(r.operacion(id).unwrap().unwrap().elementos, v);
        assert!(r.notas().ignorados().unwrap().is_empty());
    }
}

#[test]
fn los_planes_viejos_se_olvidan_y_el_historial_no() {
    let c = Caja::nueva().unwrap();
    let (mut r, _) = Registro::abrir(c.ruta()).unwrap();
    let viejo = r.guardar_plan(0, false, &mut [uno("a")]).unwrap();
    let hecho = r.guardar_plan(0, false, &mut [uno("b")]).unwrap();
    r.empezar(hecho, ModoLimpieza::Definitivo, &[], 0, None)
        .unwrap();
    r.guardar_plan(90_000_000, false, &mut [uno("c")]).unwrap();
    assert!(r.operacion(viejo).unwrap().is_none());
    assert!(r.operacion(hecho).unwrap().is_some());
}

#[test]
fn una_base_danada_se_deja_y_se_empieza_otra() {
    let c = Caja::nueva().unwrap();
    // 0xA5 repetido no es una base de datos.
    let mala = c.archivo("historial.db", 8192).unwrap();
    let antes = std::fs::read(&mala).unwrap();
    let (mut r, danado) = Registro::abrir(c.ruta()).unwrap();
    assert_eq!(danado.as_deref(), Some(mala.as_path()));
    let id = r.guardar_plan(1, false, &mut [uno("a")]).unwrap();
    drop(r);
    assert_eq!(std::fs::read(&mala).unwrap(), antes, "la dañada no se toca");
    let (r, danado) = Registro::abrir(c.ruta()).unwrap();
    assert!(danado.is_none(), "solo se avisa una vez");
    assert!(r.operacion(id).unwrap().is_some());
    assert!(r.ruta().ends_with("historial-2.db"));
}

#[test]
fn no_abre_una_version_mas_nueva() {
    let c = Caja::nueva().unwrap();
    let (r, _) = Registro::abrir(c.ruta()).unwrap();
    r.con.pragma_update(None, "user_version", 99).unwrap();
    drop(r);
    assert!(matches!(Registro::abrir(c.ruta()), Err(Error::MasNuevo)));
}

#[cfg(unix)]
#[test]
fn las_rutas_conservan_sus_bytes() {
    use std::os::unix::ffi::OsStrExt;
    let c = Caja::nueva().unwrap();
    let (mut r, _) = Registro::abrir(c.ruta()).unwrap();
    let mut e = uno("x");
    e.ruta = Path::new(std::ffi::OsStr::from_bytes(b"/a/\xff\n\xfe")).into();
    let mut v = [e];
    let id = r.guardar_plan(1, false, &mut v).unwrap();
    assert_eq!(r.operacion(id).unwrap().unwrap().elementos, v);
}
