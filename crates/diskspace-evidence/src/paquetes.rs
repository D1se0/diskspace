//! Quién instaló algo.

use diskspace_core::Evidencia;
use std::path::{Path, PathBuf};

/// Programas instalados fuera de las carpetas protegidas.
#[cfg(windows)]
pub(crate) fn instalados() -> Vec<(PathBuf, String)> {
    use winreg::RegKey;
    use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
    let mut v = Vec::new();
    for raiz in [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE] {
        for k in [
            r"Software\Microsoft\Windows\CurrentVersion\Uninstall",
            r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall",
        ] {
            let Ok(clave) = RegKey::predef(raiz).open_subkey(k) else {
                continue;
            };
            for n in clave.enum_keys().flatten() {
                let Ok(p) = clave.open_subkey(&n) else {
                    continue;
                };
                let texto = |c: &str| p.get_value::<String, _>(c).ok();
                let Some(donde) = texto("InstallLocation").map(|s| s.trim_matches('"').to_owned())
                else {
                    continue;
                };
                // Una raíz o una ruta vacía marcarían el disco entero.
                if Path::new(&donde).components().count() > 2 {
                    v.push((
                        crate::referencias::larga(Path::new(&donde)),
                        texto("DisplayName").unwrap_or(n),
                    ));
                }
            }
        }
    }
    v
}

/// En Linux y macOS los paquetes viven en carpetas ya protegidas.
#[cfg(not(windows))]
pub(crate) fn instalados() -> Vec<(PathBuf, String)> {
    Vec::new()
}

/// Paquete que instaló una ruta del sistema. Se busca solo al abrir su ficha.
#[cfg(target_os = "linux")]
pub(crate) fn dueno(ruta: &Path) -> Option<Evidencia> {
    use diskspace_core::{EstadoEvidencia as E, TipoEvidencia as T};
    const SISTEMA: [&str; 7] = ["/usr", "/opt", "/etc", "/bin", "/sbin", "/lib", "/lib64"];
    if !SISTEMA
        .iter()
        .any(|s| ruta.starts_with(s) && ruta != Path::new(s))
    {
        return None;
    }
    let e = match buscar(ruta) {
        Some(Some(p)) => Evidencia::nueva(T::Propietario, E::EnContra).con(
            format!("Lo instaló el paquete «{p}»."),
            format!("Installed by the “{p}” package."),
        ),
        Some(None) => Evidencia::nueva(T::Propietario, E::NoComprobable).con(
            "Ningún paquete lo reclama; quizá se instaló a mano.",
            "No package claims it; it may have been installed by hand.",
        ),
        None => Evidencia::nueva(T::Propietario, E::NoComprobable).con(
            "No sé leer el gestor de paquetes de este sistema.",
            "I cannot read this system's package manager.",
        ),
    };
    Some(e)
}

#[cfg(not(target_os = "linux"))]
pub(crate) fn dueno(_: &Path) -> Option<Evidencia> {
    None
}

/// `None` si no hay un gestor conocido; `Some(None)` si nadie la reclama.
#[cfg(target_os = "linux")]
fn buscar(ruta: &Path) -> Option<Option<String>> {
    use std::os::unix::ffi::OsStrExt;
    let r = ruta.as_os_str().as_bytes();
    let linea = |t: &[u8], r: &[u8]| t.split(|b| *b == b'\n').any(|l| l == r);
    if let Ok(d) = std::fs::read_dir("/var/lib/dpkg/info") {
        for f in d
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x == "list"))
        {
            if linea(&std::fs::read(&f).unwrap_or_default(), r) {
                let n = f
                    .file_stem()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned();
                return Some(Some(n.split(':').next().unwrap_or_default().to_owned()));
            }
        }
        return Some(None);
    }
    let d = std::fs::read_dir("/var/lib/pacman/local").ok()?;
    // pacman las guarda sin la barra inicial y con barra final en las carpetas.
    let sin = &r[1..];
    let con = [sin, b"/"].concat();
    for p in d.flatten().map(|e| e.path()) {
        let t = std::fs::read(p.join("files")).unwrap_or_default();
        if linea(&t, sin) || linea(&t, &con) {
            return Some(Some(
                p.file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned(),
            ));
        }
    }
    Some(None)
}
