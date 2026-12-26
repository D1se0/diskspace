//! Crea el conjunto sintético: `diskspace-pruebas <carpeta nueva> <archivos>`.
fn main() -> std::io::Result<()> {
    let a: Vec<String> = std::env::args().collect();
    let [_, destino, total] = a.as_slice() else {
        return Err(std::io::Error::other(
            "uso: diskspace-pruebas <carpeta nueva> <archivos>",
        ));
    };
    diskspace_pruebas::sintetico(
        destino.as_ref(),
        total.parse().map_err(std::io::Error::other)?,
    )
}
