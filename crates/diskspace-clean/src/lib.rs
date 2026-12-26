//! Única crate que puede modificar archivos del usuario.
//!
//! El recorrido es siempre el mismo: plan con la identidad de cada cosa,
//! revisión, comprobación justo antes de actuar, anotación en el registro,
//! acción y comprobación de lo que ha pasado. Todo lo que no cuadra se deja
//! donde está.

mod borrado;
mod exportar;
mod fallo;
mod inventario;
mod mover;
mod papelera;
#[cfg(test)]
mod pruebas;
mod taller;

pub use exportar::{Formato, celda, guardar_nuevo};
pub use fallo::Fallo;
#[cfg(target_os = "linux")]
pub use papelera::papelera_en;
pub use papelera::{Lugar, Objetivo, Papelera, papelera_del_sistema};
pub use taller::{Candidato, Paso, Taller};
