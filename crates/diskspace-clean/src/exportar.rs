//! El historial en un archivo que se puede abrir con otros programas.

use crate::fallo::{Fallo, R};
use crate::taller::Taller;
use diskspace_core::{MotivoLimpieza as M, Operacion};
use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};

/// Formato de exportación.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Formato {
    /// Todo, con las evidencias.
    Json,
    /// Una fila por elemento.
    Csv,
}

impl Taller {
    /// Escribe el historial en un archivo nuevo de `carpeta`, sin sobrescribir
    /// ninguno, y devuelve su ruta.
    ///
    /// # Errors
    /// Si no se puede leer el registro o escribir el archivo.
    pub fn exportar(&self, carpeta: &Path, f: Formato) -> R<PathBuf> {
        let ext = match f {
            Formato::Json => "json",
            Formato::Csv => "csv",
        };
        guardar_nuevo(
            carpeta,
            "diskspace-historial",
            ext,
            &texto(&self.historial()?, f)?,
        )
    }
}

/// Escribe un archivo nuevo con la fecha de hoy en el nombre, sin sobrescribir
/// ninguno, y devuelve su ruta.
///
/// # Errors
/// Si no se puede escribir.
pub fn guardar_nuevo(carpeta: &Path, base: &str, ext: &str, t: &str) -> R<PathBuf> {
    let dia = jiff::ZonedDateTime::now().strftime("%Y-%m-%d");
    for n in 1..1000 {
        let cola = if n == 1 {
            String::new()
        } else {
            format!("-{n}")
        };
        let p = carpeta.join(format!("{base}-{dia}{cola}.{ext}"));
        match OpenOptions::new().write(true).create_new(true).open(&p) {
            Ok(mut a) => {
                a.write_all(t.as_bytes())?;
                a.sync_all()?;
                return Ok(p);
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e.into()),
        }
    }
    Err(M::DestinoOcupado.into())
}

/// El historial como texto.
pub(crate) fn texto(v: &[Operacion], f: Formato) -> R<String> {
    if f == Formato::Json {
        return serde_json::to_string_pretty(
            &serde_json::json!({ "version": 1, "operaciones": v }),
        )
        .map(|s| s + "\n")
        .map_err(|e| Fallo::con(M::Otro, e));
    }
    let mut s = String::from(
        "operacion,fecha,modo,nombre,ruta,veredicto,bytes,archivos,estado,motivo,detalle\r\n",
    );
    for o in v {
        let fecha = jiff::Timestamp::from_millisecond(o.fecha)
            .map(|t| t.to_string())
            .unwrap_or_default();
        for e in &o.elementos {
            let campos = [
                o.id.to_string(),
                fecha.clone(),
                simple(&o.modo)?,
                e.nombre.es.clone(),
                e.ruta.clone(),
                simple(&e.veredicto)?,
                e.en_disco.to_string(),
                e.archivos.to_string(),
                simple(&e.estado)?,
                e.motivo
                    .map(|m| simple(&m))
                    .transpose()?
                    .unwrap_or_default(),
                e.detalle.clone().unwrap_or_default(),
            ];
            let fila: Vec<String> = campos.iter().map(|c| celda(c)).collect();
            s.push_str(&fila.join(","));
            s.push_str("\r\n");
        }
    }
    Ok(s)
}

/// Un valor simple, como `en-papelera`, sin comillas.
fn simple(v: &impl serde::Serialize) -> R<String> {
    serde_json::to_string(v)
        .map(|s| s.trim_matches('"').to_owned())
        .map_err(|e| Fallo::con(M::Otro, e))
}

/// Un nombre de archivo que empieza por `=` no debe ser una fórmula al abrirlo
/// en una hoja de cálculo.
#[must_use]
pub fn celda(s: &str) -> String {
    let peligro = s.starts_with(['=', '+', '-', '@', '\t', '\r']);
    let s = if peligro {
        format!("'{s}")
    } else {
        s.to_owned()
    };
    if peligro || s.contains(['"', ',', '\n', '\r']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn celdas_seguras() {
        assert_eq!(celda("normal"), "normal");
        assert_eq!(celda("a,\"b\""), "\"a,\"\"b\"\"\"");
        assert_eq!(celda("=HYPERLINK(1)"), "\"'=HYPERLINK(1)\"");
    }
}
