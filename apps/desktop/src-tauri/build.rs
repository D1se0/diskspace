//! Genera el contexto de Tauri y un permiso por cada orden declarada.

const ORDENES: &[&str] = &[
    "ubicaciones",
    "analizar",
    "pausar",
    "cancelar",
    "disco",
    "zonas",
    "hijos",
    "ficha",
    "propuesta",
    "registro",
    "planificar",
    "ejecutar",
    "detener",
    "restaurar",
    "vaciar",
    "historial",
    "exportar",
    "reunir",
    "buscar",
    "buscar_copias",
    "cancelar_copias",
    "copias",
    "planificar_copias",
    "proyectos",
    "fotos",
    "comparar",
    "olvidar_fotos",
    "ignorados",
    "liberar",
    "ignorar",
    "no_ignorar",
    "informe",
    "abrir_ubicacion",
    "ampliar",
    "version",
    "buscar_actualizacion",
    "instalar_actualizacion",
];

fn main() {
    tauri_build::try_build(
        tauri_build::Attributes::new()
            .app_manifest(tauri_build::AppManifest::new().commands(ORDENES)),
    )
    .expect("no se pudo preparar la compilación de Tauri");
}
