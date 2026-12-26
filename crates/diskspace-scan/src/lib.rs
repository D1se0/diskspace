//! Escaneo paralelo y contabilidad honesta del espacio. Solo lee.
//!
//! No sigue enlaces, junctions ni montajes: por eso no puede entrar en ciclos.

mod arbol;
mod recorrido;

pub use arbol::{Arbol, Indice, RAIZ, Totales, Vista, marca};
pub use diskspace_platform::{Espacio, Volumen};
pub use recorrido::{Control, Opciones, Progreso};

use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Por qué no se pudo empezar.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// La ruta no existe o no se puede leer.
    #[error("no se puede abrir la ruta: {0}")]
    Abrir(#[from] io::Error),
    /// Se pidió analizar algo que no es una carpeta.
    #[error("la ruta no es una carpeta")]
    NoEsCarpeta,
}

/// Motivo por el que falta algo en el resultado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Clase {
    /// El sistema no deja leerlo.
    SinPermiso,
    /// Se borró mientras se analizaba.
    Desaparecido,
    /// Cualquier otro error.
    Otro,
}

/// Algo que no se pudo leer.
#[derive(Debug, Clone)]
pub struct Problema {
    /// Carpeta afectada.
    pub ruta: PathBuf,
    /// Motivo.
    pub clase: Clase,
    /// Explicación del sistema.
    pub detalle: String,
}

/// Resultado de un análisis, completo o parcial.
#[derive(Debug)]
pub struct Analisis {
    /// Todo lo leído.
    pub arbol: Arbol,
    /// Datos del volumen.
    pub volumen: Volumen,
    /// Capacidad y ocupación según el sistema.
    pub espacio: Option<Espacio>,
    /// Lo que no se pudo leer.
    pub problemas: Vec<Problema>,
    /// Se detuvo antes de terminar.
    pub cancelado: bool,
    /// Tiempo hasta leer las primeras entradas.
    pub primer_resultado: Duration,
    /// Tiempo total.
    pub duracion: Duration,
}

impl Analisis {
    /// Lo que el sistema da por ocupado menos lo encontrado. Solo tiene sentido
    /// al analizar un volumen entero; puede ser negativo si hay clones.
    #[must_use]
    pub fn diferencia(&self) -> Option<i128> {
        let e = self
            .espacio
            .filter(|_| self.volumen.es_raiz && !self.cancelado)?;
        Some(i128::from(e.usado) - i128::from(self.arbol.ver(RAIZ).total.en_disco))
    }

    /// Lo recuperable es un máximo: puede haber bloques compartidos, instantáneas
    /// o, en NTFS, archivos pequeños con otro nombre fuera de lo analizado.
    #[must_use]
    pub fn es_maximo(&self) -> bool {
        self.volumen.comparte_bloques() || self.volumen.admite_instantaneas()
    }
}

/// Analiza una carpeta. `avisar` recibe como mucho diez avisos por segundo,
/// con el árbol parcial, y se ejecuta en el hilo que llama.
///
/// # Errors
/// Si la ruta no existe, no se puede leer o no es una carpeta.
pub fn analizar(
    ruta: &Path,
    opciones: &Opciones,
    control: &Control,
    avisar: &mut dyn FnMut(&Progreso, &Arbol),
) -> Result<Analisis, Error> {
    recorrido::analizar(ruta, opciones, control, avisar)
}

/// Quita del análisis elementos que ya no están en el disco y corrige las
/// sumas. Devuelve, para cada uno, lo que necesita [`revivir`].
pub fn quitar(analisis: &mut Analisis, nodos: &[Indice]) -> Vec<Vec<Indice>> {
    recorrido::quitar(analisis, nodos)
}

/// Devuelve al análisis un elemento que ha vuelto a su sitio tal como estaba.
/// `false` si hay que volver a leer su carpeta.
pub fn revivir(analisis: &mut Analisis, quitados: &[Indice]) -> bool {
    let r = analisis.arbol.revivir(quitados);
    if r {
        analisis.arbol.cerrar();
    }
    r
}

/// Vuelve a leer una sola carpeta del análisis y corrige las sumas.
///
/// # Errors
/// Si la carpeta ya no existe; en ese caso hay que reanalizar su madre.
pub fn reanalizar(
    analisis: &mut Analisis,
    carpeta: Indice,
    opciones: &Opciones,
    control: &Control,
    avisar: &mut dyn FnMut(&Progreso, &Arbol),
) -> Result<(), Error> {
    recorrido::reanalizar(analisis, carpeta, opciones, control, avisar)
}
