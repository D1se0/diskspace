//! Cómo pinta la ventana en Linux.

/// Sin una tarjeta gráfica de verdad, WebKitGTK comparte cada fotograma por un
/// camino pensado para ella y se atasca más de 100 ms. Aquí se elige el otro,
/// salvo que la persona ya haya decidido. Va al principio de `main`: con más de
/// un hilo no hace nada.
#[cfg(target_os = "linux")]
#[allow(unsafe_code)]
pub fn preparar() {
    const VARIABLE: &str = "WEBKIT_DISABLE_DMABUF_RENDERER";
    if un_solo_hilo()
        && std::env::var_os(VARIABLE).is_none()
        && !hay_tarjeta(std::path::Path::new("/sys/class/drm"))
    {
        // SAFETY: se acaba de comprobar que este es el único hilo del proceso,
        // así que nadie puede leer el entorno a la vez.
        unsafe { std::env::set_var(VARIABLE, "1") };
    }
}

/// En los demás sistemas no hace falta nada.
#[cfg(not(target_os = "linux"))]
pub fn preparar() {}

#[cfg(target_os = "linux")]
fn un_solo_hilo() -> bool {
    std::fs::read_dir("/proc/self/task").is_ok_and(|d| d.count() == 1)
}

/// Si algún dispositivo que dibuja es una tarjeta y no una simulada.
#[cfg(target_os = "linux")]
fn hay_tarjeta(clase: &std::path::Path) -> bool {
    const SIMULADAS: [&str; 7] = [
        "vmwgfx",
        "virtio_gpu",
        "virtio-pci",
        "vboxvideo",
        "qxl",
        "bochs-drm",
        "vgem",
    ];
    std::fs::read_dir(clase)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().starts_with("renderD"))
        .filter_map(|e| std::fs::canonicalize(e.path().join("device/driver")).ok())
        .any(|d| {
            d.file_name()
                .is_some_and(|n| !SIMULADAS.iter().any(|s| *s == n))
        })
}

#[cfg(all(test, target_os = "linux"))]
mod pruebas {
    use super::hay_tarjeta;
    use std::{fs, os::unix::fs::symlink};

    #[test]
    fn con_mas_hilos_no_toca_el_entorno() {
        // Las pruebas corren en un hilo aparte: aquí siempre hay al menos dos.
        assert!(!super::un_solo_hilo());
    }

    #[test]
    fn distingue_una_tarjeta_de_una_simulada() {
        let d = tempfile::tempdir().unwrap();
        let clase = d.path().join("drm");
        let poner = |nodo: &str, controlador: &str| {
            let c = d.path().join("drivers").join(controlador);
            fs::create_dir_all(&c).unwrap();
            fs::create_dir_all(clase.join(nodo).join("device")).unwrap();
            symlink(c, clase.join(nodo).join("device/driver")).unwrap();
        };
        assert!(!hay_tarjeta(&clase), "sin nada");
        poner("card0", "amdgpu");
        assert!(!hay_tarjeta(&clase), "solo salida de imagen");
        poner("renderD128", "vmwgfx");
        assert!(!hay_tarjeta(&clase), "máquina virtual");
        poner("renderD129", "i915");
        assert!(hay_tarjeta(&clase), "con una basta");
    }
}
