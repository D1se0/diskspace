//! Identificación: qué es cada cosa y si se puede retirar.
//!
//! El resultado es determinista: mismas entradas, mismo veredicto.

mod buscador;
mod camino;
mod clasificacion;
mod consulta;
mod esquema;
mod modelo;
mod producto;
pub mod proteccion;
#[cfg(test)]
mod pruebas;
mod tipos;

pub use camino::{Contexto, So};
pub use clasificacion::{Clasificacion, Unidad};
pub use consulta::{Peticion, leer_tamano};
pub use esquema::{Accion, Bloqueos, Catalogo, Regla, cargar};
pub use modelo::{Comprobador, Consultado, Modelo, Senal, SinComprobar};
pub use producto::EnProyecto;

use std::sync::LazyLock;

/// El catálogo incluido en el programa, ya validado al compilar.
#[allow(clippy::expect_used)]
pub static CATALOGO: LazyLock<Catalogo> = LazyLock::new(|| {
    cargar(
        include_str!("../../../rules/textos.toml"),
        &[
            include_str!("../../../rules/desarrollo.toml"),
            include_str!("../../../rules/sistema.toml"),
        ],
    )
    .expect("build.rs ya ha validado las reglas")
});
