//! Lo que la persona espera delante de la pantalla, sobre 60.000 archivos.
//! `scripts/rendimiento.sh` lo compara con otra versión.

use criterion::{Criterion, criterion_group, criterion_main};
use diskspace_core::{Busqueda, Orden};
use diskspace_pruebas::{Caja, sintetico};
use diskspace_sesion::Sesion;
use std::{hint::black_box, time::Duration};

fn medir(c: &mut Criterion) {
    let caja = Caja::nueva().expect("carpeta temporal");
    let raiz = caja.ruta().join("disco");
    sintetico(&raiz, 60_000).expect("conjunto sintético");
    let s = Sesion::nueva();
    let analizar = || s.analizar(&raiz, &mut |_| ()).expect("análisis");
    analizar();

    let mut g = c.benchmark_group("sesion");
    g.warm_up_time(Duration::from_secs(1))
        .measurement_time(Duration::from_secs(5));
    g.sample_size(20).bench_function("analizar", |b| {
        b.iter(|| black_box(analizar()));
    });
    g.sample_size(50);
    // El orden cambia en cada vuelta: así no se mide la respuesta ya guardada.
    let mut vuelta = 0_u32;
    for (nombre, texto) in [
        ("buscar por nombre", "index"),
        ("buscar con filtros", "tamaño:>1KB edad:<10a"),
    ] {
        g.bench_function(nombre, |b| {
            b.iter(|| {
                vuelta += 1;
                black_box(s.buscar(&Busqueda {
                    texto: format!("{texto} -zz{vuelta}"),
                    orden: Orden::EnDisco,
                    desc: true,
                    desde: 0,
                    cuantos: 100,
                }))
            });
        });
    }
    g.finish();
}

criterion_group!(grupo, medir);
criterion_main!(grupo);
