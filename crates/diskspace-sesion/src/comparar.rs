//! Qué ha cambiado entre dos análisis de la misma carpeta.

use diskspace_scan::{Arbol, Indice, RAIZ};
use diskspace_store::Retrato;
use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::path::PathBuf;

/// Cosas que se recuerdan de cada análisis. Bastan para explicar casi todo y
/// ocupan un par de MB.
const NODOS: usize = 20_000;
/// Por debajo de esto un cambio no se nombra.
const MINIMO: u64 = 1 << 20;

/// Lo mayor de un análisis.
pub(crate) fn retratar(a: &Arbol) -> Retrato {
    let n = u32::try_from(a.len()).unwrap_or(u32::MAX);
    let peso = |i: Indice| a.ver(i).total.en_disco;
    // Cuántos hay por cada tamaño, en potencias de dos.
    let mut por_tamano = [0usize; 65];
    for i in (1..n).filter(|i| a.vivo(*i)) {
        por_tamano[(64 - peso(i).leading_zeros()) as usize] += 1;
    }
    let mut minimo = MINIMO;
    while por_tamano[(64 - minimo.leading_zeros()) as usize..]
        .iter()
        .sum::<usize>()
        > NODOS
    {
        minimo *= 2;
    }
    let mut sitio: HashMap<Indice, u32> = HashMap::from([(RAIZ, 0)]);
    let mut nodos = vec![(0, OsString::new(), peso(RAIZ))];
    for i in 1..n {
        // Una carpeta pesa al menos lo que cualquiera de sus hijos, salvo que
        // un enlace duro se cuente en otro sitio: entonces no se guarda.
        if a.vivo(i)
            && peso(i) >= minimo
            && let Some(p) = a.padre(i).and_then(|p| sitio.get(&p)).copied()
        {
            sitio.insert(i, u32::try_from(nodos.len()).unwrap_or(u32::MAX));
            nodos.push((p, a.nombre(i).into_owned(), peso(i)));
        }
    }
    Retrato { minimo, nodos }
}

/// Un cambio, aún sin su capa.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Diferencia {
    pub nodo: Option<Indice>,
    pub ruta: PathBuf,
    pub antes: Option<u64>,
    pub ahora: Option<u64>,
    pub diferencia: i64,
}

struct Comparador<'a> {
    a: &'a Arbol,
    viejo: &'a Retrato,
    hijos: HashMap<u32, Vec<u32>>,
    minimo: u64,
    v: Vec<Diferencia>,
}

fn resta(x: u64, y: u64) -> i64 {
    i64::try_from(i128::from(x) - i128::from(y)).unwrap_or(0)
}

/// Los cambios, cada byte atribuido una sola vez al sitio más concreto que lo
/// explica, y la suma de los que son demasiado pequeños para nombrarlos.
pub(crate) fn comparar(a: &Arbol, viejo: &Retrato) -> (Vec<Diferencia>, u64, i64) {
    let mut hijos: HashMap<u32, Vec<u32>> = HashMap::new();
    for (n, x) in (0u32..).zip(&viejo.nodos).skip(1) {
        // Un hijo va siempre después de su padre: lo demás no se entiende.
        if x.0 < n {
            hijos.entry(x.0).or_default().push(n);
        }
    }
    let mut c = Comparador {
        a,
        viejo,
        hijos,
        minimo: viejo.minimo.max(MINIMO),
        v: Vec::new(),
    };
    let total = resta(
        a.ver(RAIZ).total.en_disco,
        viejo.nodos.first().map_or(0, |n| n.2),
    );
    let explicado = c.bajar(RAIZ, 0, a.raiz().to_owned());
    c.v.sort_by(|x, y| {
        (y.diferencia.unsigned_abs(), &x.ruta).cmp(&(x.diferencia.unsigned_abs(), &y.ruta))
    });
    (c.v, c.minimo, total - explicado)
}

impl Comparador<'_> {
    /// Compara una carpeta que está en los dos. Devuelve cuánto ha explicado.
    fn bajar(&mut self, i: Indice, o: u32, ruta: PathBuf) -> i64 {
        let antes = self.viejo.nodos.get(o as usize).map_or(0, |n| n.2);
        let ahora = self.a.ver(i).total.en_disco;
        let mut explicado = 0;
        let viejo = self.viejo;
        let mut quedan: HashMap<&OsStr, u32> = self
            .hijos
            .remove(&o)
            .unwrap_or_default()
            .into_iter()
            .map(|n| (viejo.nodos[n as usize].1.as_os_str(), n))
            .collect();
        let suyos: Vec<Indice> = self.a.hijos(i).map(|h| h.indice).collect();
        for h in suyos {
            let nombre = self.a.nombre(h);
            let peso = self.a.ver(h).total.en_disco;
            if let Some(n) = quedan.remove(&*nombre) {
                explicado += self.bajar(h, n, ruta.join(&*nombre));
            } else if peso >= self.minimo {
                explicado += resta(peso, 0);
                self.v.push(Diferencia {
                    nodo: Some(h),
                    ruta: ruta.join(&*nombre),
                    antes: None,
                    ahora: Some(peso),
                    diferencia: resta(peso, 0),
                });
            }
        }
        for (nombre, n) in quedan {
            let peso = viejo.nodos[n as usize].2;
            if peso >= self.minimo {
                explicado -= resta(peso, 0);
                self.v.push(Diferencia {
                    nodo: None,
                    ruta: ruta.join(nombre),
                    antes: Some(peso),
                    ahora: None,
                    diferencia: resta(0, peso),
                });
            }
        }
        let d = resta(ahora, antes) - explicado;
        if d.unsigned_abs() < self.minimo {
            return explicado;
        }
        self.v.push(Diferencia {
            nodo: Some(i),
            ruta,
            antes: Some(antes),
            ahora: Some(ahora),
            diferencia: d,
        });
        explicado + d
    }
}
