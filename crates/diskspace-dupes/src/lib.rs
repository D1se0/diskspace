//! Archivos con el mismo contenido, byte a byte. Solo lee.
//!
//! Se descarta de menos a más trabajo: tamaño, un trozo del principio y otro
//! del final, y el resumen BLAKE3 de todo el contenido. Antes de retirar una
//! copia, `diskspace-clean` vuelve a compararla con [`iguales`].

use diskspace_platform::{Entrada, abrir_contenido, describir, numero_enlaces};
use rayon::prelude::*;
use std::collections::BTreeMap;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::time::{Duration, Instant};

/// Lo que se lee de cada extremo antes de leer el archivo entero.
const TROZO: usize = 64 * 1024;
/// Lecturas a la vez. Más no van más deprisa y castigan a un disco mecánico.
const HILOS: usize = 4;

/// Un archivo que se quiere comparar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Archivo {
    /// Lo que quiera quien llama para reconocerlo.
    pub clave: u32,
    /// Dónde está.
    pub ruta: PathBuf,
    /// Lo que medía al analizar.
    pub bytes: u64,
}

/// Archivos idénticos: siempre dos o más.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grupo {
    /// Lo que mide cada uno.
    pub bytes: u64,
    /// Sus claves, en el orden en que llegaron.
    pub claves: Vec<u32>,
}

/// Lo leído hasta ahora.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Progreso {
    /// Archivos ya decididos.
    pub hechos: u32,
    /// Archivos que coinciden en tamaño con otro.
    pub total: u32,
    /// Bytes leídos.
    pub leido: u64,
}

/// Resultado, completo o hasta donde se llegó.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Hallado {
    /// De más a menos espacio repetido.
    pub grupos: Vec<Grupo>,
    /// Archivos que coincidían en tamaño y se han comparado.
    pub revisados: u32,
    /// No se dejaron leer, o cambiaron mientras tanto.
    pub sin_leer: u32,
    /// Se detuvo antes de acabar.
    pub cancelado: bool,
}

/// Por qué no se ha terminado de leer un archivo.
enum Falta {
    Cancelado,
    Ilegible,
}

impl From<io::Error> for Falta {
    fn from(_: io::Error) -> Self {
        Self::Ilegible
    }
}

struct Lector<'a> {
    cancelar: &'a AtomicBool,
    leido: AtomicU64,
    hechos: AtomicU32,
    total: u32,
    avisar: &'a (dyn Fn(Progreso) + Sync),
    ultimo: Mutex<Instant>,
}

impl Lector<'_> {
    fn sigue(&self) -> Result<(), Falta> {
        if self.cancelar.load(Ordering::Relaxed) {
            return Err(Falta::Cancelado);
        }
        // Como mucho diez avisos por segundo; si otro hilo está avisando, vale.
        if let Ok(mut u) = self.ultimo.try_lock()
            && u.elapsed() > Duration::from_millis(100)
        {
            *u = Instant::now();
            (self.avisar)(Progreso {
                hechos: self.hechos.load(Ordering::Relaxed),
                total: self.total,
                leido: self.leido.load(Ordering::Relaxed),
            });
        }
        Ok(())
    }

    fn resumir(&self, a: &Archivo, entero: bool) -> Result<[u8; 32], Falta> {
        self.sigue()?;
        let antes = describir(&a.ruta)?;
        // Con otro nombre en cualquier parte, borrar este no libera nada.
        if antes.logico != a.bytes || numero_enlaces(&a.ruta)? != 1 {
            return Err(Falta::Ilegible);
        }
        let mut f = abrir_contenido(&a.ruta)?;
        let mut h = blake3::Hasher::new();
        if entero {
            let mut b = vec![0; 1 << 20];
            loop {
                let n = f.read(&mut b)?;
                if n == 0 {
                    break;
                }
                h.update(&b[..n]);
                self.leido.fetch_add(n as u64, Ordering::Relaxed);
                self.sigue()?;
            }
        } else {
            let mut b = vec![0; TROZO];
            f.read_exact(&mut b)?;
            h.update(&b);
            f.seek(SeekFrom::End(-(TROZO as i64)))?;
            f.read_exact(&mut b)?;
            h.update(&b);
            self.leido.fetch_add(2 * TROZO as u64, Ordering::Relaxed);
        }
        if !igual_por_fuera(&antes, &describir(&a.ruta)?) {
            return Err(Falta::Ilegible);
        }
        Ok(*h.finalize().as_bytes())
    }

    /// Separa por contenido un grupo de archivos que hasta ahora coinciden.
    fn separar(&self, g: Vec<Archivo>, entero: bool, r: &Resto) -> Vec<Vec<Archivo>> {
        let resumidos: Vec<_> = g
            .into_par_iter()
            .map(|a| (self.resumir(&a, entero), a))
            .collect();
        let mut m: BTreeMap<[u8; 32], Vec<Archivo>> = BTreeMap::new();
        for (h, a) in resumidos {
            match h {
                Ok(h) => m.entry(h).or_default().push(a),
                Err(Falta::Cancelado) => r.cancelado.store(true, Ordering::Relaxed),
                Err(Falta::Ilegible) => {
                    r.sin_leer.fetch_add(1, Ordering::Relaxed);
                    self.hechos.fetch_add(1, Ordering::Relaxed);
                }
            }
        }
        let (varios, solos): (Vec<_>, Vec<_>) = m.into_values().partition(|v| v.len() > 1);
        self.hechos.fetch_add(corto(solos.len()), Ordering::Relaxed);
        if entero {
            let n = varios.iter().map(Vec::len).sum();
            self.hechos.fetch_add(corto(n), Ordering::Relaxed);
        }
        varios
    }
}

#[derive(Default)]
struct Resto {
    cancelado: AtomicBool,
    sin_leer: AtomicU32,
}

fn corto(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

fn igual_por_fuera(a: &Entrada, b: &Entrada) -> bool {
    (a.tipo, a.id, a.logico, a.modificado, a.nanos)
        == (b.tipo, b.id, b.logico, b.modificado, b.nanos)
}

/// Busca los que tienen el mismo contenido. Los vacíos no cuentan: no ocupan.
///
/// Si se cancela, devuelve los grupos ya confirmados.
pub fn buscar(
    archivos: Vec<Archivo>,
    cancelar: &AtomicBool,
    avisar: &(dyn Fn(Progreso) + Sync),
) -> Hallado {
    let mut tamanos: BTreeMap<u64, Vec<Archivo>> = BTreeMap::new();
    for a in archivos.into_iter().filter(|a| a.bytes > 0) {
        tamanos.entry(a.bytes).or_default().push(a);
    }
    tamanos.retain(|_, v| v.len() > 1);
    let total = corto(tamanos.values().map(Vec::len).sum());
    let l = Lector {
        cancelar,
        leido: AtomicU64::new(0),
        hechos: AtomicU32::new(0),
        total,
        avisar,
        ultimo: Mutex::new(Instant::now()),
    };
    let r = Resto::default();
    let trabajo = || {
        // Primero lo que más espacio puede devolver: así, al cancelar, queda lo útil.
        let mut porciones: Vec<_> = tamanos.into_iter().collect();
        porciones.sort_by_key(|(n, v)| std::cmp::Reverse((n * (v.len() as u64 - 1), *n)));
        let mut grupos: Vec<Grupo> = porciones
            .into_iter()
            .flat_map(|(bytes, v)| {
                let parciales = if bytes > 2 * TROZO as u64 {
                    l.separar(v, false, &r)
                } else {
                    vec![v]
                };
                parciales
                    .into_iter()
                    .flat_map(|p| l.separar(p, true, &r))
                    .map(|p| Grupo {
                        bytes,
                        claves: p.into_iter().map(|a| a.clave).collect(),
                    })
                    .collect::<Vec<_>>()
            })
            .collect();
        grupos.sort_by(|a, b| {
            let sobra = |g: &Grupo| g.bytes * (g.claves.len() as u64 - 1);
            sobra(b).cmp(&sobra(a)).then(a.claves.cmp(&b.claves))
        });
        grupos
    };
    let grupos = match rayon::ThreadPoolBuilder::new().num_threads(HILOS).build() {
        Ok(p) => p.install(trabajo),
        Err(_) => trabajo(),
    };
    Hallado {
        grupos,
        revisados: total,
        sin_leer: r.sin_leer.into_inner(),
        cancelado: r.cancelado.into_inner(),
    }
}

/// Compara dos archivos byte a byte. `false` también si alguno cambia mientras
/// se lee: ante la duda, no son iguales.
///
/// # Errors
/// Si alguno no se puede leer entero, o se cancela.
pub fn iguales(a: &Path, b: &Path, cancelar: &AtomicBool) -> io::Result<bool> {
    let antes = (describir(a)?, describir(b)?);
    if antes.0.logico != antes.1.logico {
        return Ok(false);
    }
    let (mut fa, mut fb) = (abrir_contenido(a)?, abrir_contenido(b)?);
    let (mut x, mut y) = (vec![0; 1 << 20], vec![0; 1 << 20]);
    let mut quedan = antes.0.logico;
    while quedan > 0 {
        if cancelar.load(Ordering::Relaxed) {
            return Err(io::ErrorKind::Interrupted.into());
        }
        let n = usize::try_from(quedan).unwrap_or(usize::MAX).min(x.len());
        fa.read_exact(&mut x[..n])?;
        fb.read_exact(&mut y[..n])?;
        if x[..n] != y[..n] {
            return Ok(false);
        }
        quedan -= n as u64;
    }
    Ok(igual_por_fuera(&antes.0, &describir(a)?) && igual_por_fuera(&antes.1, &describir(b)?))
}

#[cfg(test)]
mod tests;
