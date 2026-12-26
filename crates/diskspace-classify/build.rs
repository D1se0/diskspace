//! Valida las reglas al compilar: una regla mal escrita no llega al binario.
#[path = "src/esquema.rs"]
#[allow(dead_code)]
mod esquema;

use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo::rerun-if-changed=../../rules");
    let leer = |n: &str| std::fs::read_to_string(Path::new("../../rules").join(n));
    esquema::cargar(
        &leer("textos.toml")?,
        &[&leer("desarrollo.toml")?, &leer("sistema.toml")?],
    )?;
    Ok(())
}
