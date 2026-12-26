//! Carpetas conocidas y volúmenes del equipo.

use std::path::PathBuf;

/// Carpeta personal.
#[must_use]
pub fn personal() -> Option<PathBuf> {
    std::env::home_dir()
        .filter(|p| p.is_absolute())
        .and_then(|p| p.canonicalize().ok())
}

/// Dónde guarda Diskspace sus datos. `DISKSPACE_DATOS` la cambia, por ejemplo
/// para probar sin tocar los del usuario.
#[must_use]
pub fn datos_propios() -> Option<PathBuf> {
    let absoluta = |v: &str| {
        std::env::var_os(v)
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
    };
    if let Some(p) = absoluta("DISKSPACE_DATOS") {
        return Some(p);
    }
    let base = if cfg!(windows) {
        absoluta("LOCALAPPDATA")
    } else if cfg!(target_os = "macos") {
        personal().map(|p| p.join("Library/Application Support"))
    } else {
        absoluta("XDG_DATA_HOME").or_else(|| personal().map(|p| p.join(".local/share")))
    };
    base.map(|b| b.join("app.diskspace.desktop"))
}

/// Carpetas del usuario que el sistema permite cambiar de sitio.
#[must_use]
pub fn conocidas() -> Vec<(&'static str, PathBuf)> {
    so::conocidas()
}

/// Volúmenes que se pueden analizar.
#[must_use]
pub fn volumenes() -> Vec<PathBuf> {
    so::volumenes()
}

/// Carpetas que `OneDrive` mantiene sincronizadas.
#[must_use]
pub fn sincronizadas() -> Vec<PathBuf> {
    ["OneDrive", "OneDriveConsumer", "OneDriveCommercial"]
        .iter()
        .filter_map(std::env::var_os)
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .collect()
}

#[cfg(target_os = "linux")]
mod so {
    use super::*;

    pub(super) fn conocidas() -> Vec<(&'static str, PathBuf)> {
        let Some(casa) = personal() else {
            return Vec::new();
        };
        let config =
            std::env::var_os("XDG_CONFIG_HOME").map_or_else(|| casa.join(".config"), PathBuf::from);
        interpretar(
            &std::fs::read_to_string(config.join("user-dirs.dirs")).unwrap_or_default(),
            &casa,
        )
    }

    fn interpretar(texto: &str, casa: &std::path::Path) -> Vec<(&'static str, PathBuf)> {
        let claves = [
            ("XDG_DOWNLOAD_DIR", "descargas"),
            ("XDG_DOCUMENTS_DIR", "documentos"),
            ("XDG_DESKTOP_DIR", "escritorio"),
            ("XDG_PICTURES_DIR", "imagenes"),
            ("XDG_VIDEOS_DIR", "videos"),
            ("XDG_MUSIC_DIR", "musica"),
        ];
        texto
            .lines()
            .filter_map(|l| {
                let (k, v) = l.trim().split_once('=')?;
                let n = claves.iter().find(|c| c.0 == k)?.1;
                let v = v.trim().trim_matches('"');
                let r = v.strip_prefix("$HOME").map_or_else(
                    || PathBuf::from(v),
                    |r| casa.join(r.trim_start_matches('/')),
                );
                r.is_absolute().then_some((n, r))
            })
            .collect()
    }

    pub(super) fn volumenes() -> Vec<PathBuf> {
        crate::linux::volumenes()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn carpetas_con_nombres_traducidos() {
            let t = "# comentario\nXDG_DOWNLOAD_DIR=\"$HOME/Descargas\"\nXDG_MUSIC_DIR=\"/datos/Música\"\nXDG_OTRA=\"x\"\nXDG_VIDEOS_DIR=\"relativa\"\n";
            let v = interpretar(t, std::path::Path::new("/home/ana"));
            assert_eq!(
                v,
                [
                    ("descargas", "/home/ana/Descargas".into()),
                    ("musica", "/datos/Música".into())
                ]
            );
        }
    }
}

#[cfg(target_os = "macos")]
mod so {
    use super::*;

    pub(super) fn conocidas() -> Vec<(&'static str, PathBuf)> {
        Vec::new()
    }

    pub(super) fn volumenes() -> Vec<PathBuf> {
        let otros = std::fs::read_dir("/Volumes")
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path());
        // El disco de arranque aparece ahí como un enlace a `/`.
        std::iter::once("/".into())
            .chain(otros.filter(|p| !p.is_symlink()))
            .collect()
    }
}

#[cfg(windows)]
#[allow(unsafe_code)]
mod so {
    use super::*;
    use std::os::windows::ffi::OsStringExt;
    use windows_sys::Win32::Storage::FileSystem::{GetDriveTypeW, GetLogicalDrives};
    use windows_sys::Win32::System::Com::CoTaskMemFree;
    use windows_sys::Win32::System::WindowsProgramming::{DRIVE_FIXED, DRIVE_REMOVABLE};
    use windows_sys::Win32::UI::Shell as sh;

    pub(super) fn conocidas() -> Vec<(&'static str, PathBuf)> {
        [
            ("descargas", sh::FOLDERID_Downloads),
            ("documentos", sh::FOLDERID_Documents),
            ("escritorio", sh::FOLDERID_Desktop),
            ("imagenes", sh::FOLDERID_Pictures),
            ("videos", sh::FOLDERID_Videos),
            ("musica", sh::FOLDERID_Music),
            ("local", sh::FOLDERID_LocalAppData),
            ("roaming", sh::FOLDERID_RoamingAppData),
        ]
        .iter()
        .filter_map(|(n, id)| {
            let mut p = std::ptr::null_mut();
            // SAFETY: `id` es válido y `p` recibe un puntero que hay que liberar.
            let r = unsafe { sh::SHGetKnownFolderPath(id, 0, std::ptr::null_mut(), &raw mut p) };
            let texto = (r == 0 && !p.is_null()).then(|| {
                // SAFETY: con éxito, `p` señala una cadena terminada en nulo.
                unsafe {
                    let n = (0..).take_while(|i| *p.add(*i) != 0).count();
                    std::ffi::OsString::from_wide(std::slice::from_raw_parts(p, n))
                }
            });
            // SAFETY: la documentación pide liberarlo siempre, también si falla.
            unsafe { CoTaskMemFree(p.cast()) };
            Some((*n, PathBuf::from(texto?)))
        })
        .collect()
    }

    pub(super) fn volumenes() -> Vec<PathBuf> {
        // SAFETY: no recibe argumentos.
        let mapa = unsafe { GetLogicalDrives() };
        (0..26u8)
            .filter(|i| mapa & (1 << i) != 0)
            .map(|i| format!("{}:\\", char::from(b'A' + i)))
            .filter(|r| {
                let w: Vec<u16> = r.encode_utf16().chain([0]).collect();
                // SAFETY: `w` termina en nulo.
                matches!(
                    unsafe { GetDriveTypeW(w.as_ptr()) },
                    DRIVE_FIXED | DRIVE_REMOVABLE
                )
            })
            .map(PathBuf::from)
            .collect()
    }
}
