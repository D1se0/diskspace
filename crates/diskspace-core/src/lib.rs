//! Tipos de dominio de Diskspace. Esta crate no hace E/S.
//!
//! Los tipos marcados con `TS` forman el contrato con la interfaz: el
//! TypeScript se genera desde aquí con `cargo test -p diskspace-core`.

mod actualizacion;
mod capa;
mod evidencia;
mod limpieza;
mod producto;
mod sesion;
mod texto;
mod veredicto;

pub use actualizacion::{
    AvanceDescarga, FalloActualizacion, MotivoActualizacion, Novedad, Version,
};
pub use capa::{Capa, Categoria, Disco, Ficha, Liberacion, OrigenFecha, Programa, Textos, Zona};
pub use evidencia::{EstadoEvidencia, Evidencia, TipoEvidencia};
pub use limpieza::{
    AvanceOperacion, ElementoHistorial, ElementoPlan, EstadoElemento, EstadoRegistro, ModoLimpieza,
    MotivoLimpieza, Operacion, Plan, Rechazo,
};
pub use producto::{
    Artefacto, AvanceCopias, Busqueda, Cambio, Comparacion, Copia, Copias, Coste, Elegido,
    EstadoGit, FormatoInforme, Foto, GrupoCopias, Hallazgo, Ignorado, Proyecto, Resultados,
    Reunion,
};
pub use sesion::{
    Avance, Consulta, EstadoSesion, Orden, Pagina, Parcial, Resumen, TipoUbicacion, Ubicacion,
    ZonaVista,
};
pub use texto::{Unidades, nombre_visible, ruta_visible};
pub use veredicto::{Veredicto, decidir};
