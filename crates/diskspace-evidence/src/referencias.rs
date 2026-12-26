//! Quién menciona una ruta: servicios, inicio automático, menús y enlaces.

use diskspace_scan::{Arbol, marca};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub(crate) struct Referencia {
    pub destino: PathBuf,
    pub origen: PathBuf,
}

/// Qué se ha revisado, para decirlo en la ficha.
pub(crate) const MIRADO: (&str, &str) = if cfg!(windows) {
    (
        "He mirado los servicios, el inicio automático, los accesos directos del menú Inicio y del escritorio, las tareas programadas que puedo leer y los enlaces simbólicos de lo analizado.",
        "I looked at services, start-up entries, Start menu and desktop shortcuts, the scheduled tasks I can read, and symbolic links in the scanned area.",
    )
} else if cfg!(target_os = "macos") {
    (
        "He mirado los agentes y servicios de arranque, y los enlaces simbólicos de lo analizado.",
        "I looked at launch agents and services, and symbolic links in the scanned area.",
    )
} else {
    (
        "He mirado los servicios de systemd, el inicio automático, los menús, las tareas programadas del sistema, la configuración de la terminal y los enlaces simbólicos de lo analizado.",
        "I looked at systemd services, autostart entries, menus, system cron jobs, shell configuration and symbolic links in the scanned area.",
    )
};

const LIMITE_TEXTO: u64 = 256 * 1024;

/// Enlaces simbólicos del árbol que salen de su propia carpeta.
pub(crate) fn enlaces(a: &Arbol) -> Vec<Referencia> {
    let n = u32::try_from(a.len()).unwrap_or(u32::MAX);
    (1..n)
        .filter(|i| a.vivo(*i) && a.ver(*i).es(marca::ENLACE) && !a.ver(*i).es(marca::NUBE))
        .filter_map(|i| {
            let origen = a.ruta(i);
            let destino = std::fs::read_link(&origen).ok()?;
            let madre = origen.parent()?;
            let destino = con_prefijo(plana(&madre.join(destino)));
            let real = como_en_disco(&destino, a.raiz());
            let v: Vec<_> = [Some(destino), real]
                .into_iter()
                .flatten()
                .filter(|d| !d.starts_with(madre))
                .map(|destino| Referencia {
                    destino,
                    origen: origen.clone(),
                })
                .collect();
            Some(v)
        })
        .flatten()
        .collect()
}

/// En Windows un enlace puede nombrar su destino en corto (`PROGRA~1`) o con otras
/// mayúsculas. Solo se consulta la unidad analizada, que ya se sabe que responde.
#[cfg(windows)]
fn como_en_disco(destino: &Path, raiz: &Path) -> Option<PathBuf> {
    let unidad = |r: &Path| {
        r.components()
            .next()
            .map(|c| c.as_os_str().to_ascii_lowercase())
    };
    if unidad(destino) != unidad(raiz) {
        return None;
    }
    destino.canonicalize().ok().filter(|r| r != destino)
}

#[cfg(not(windows))]
fn como_en_disco(_: &Path, _: &Path) -> Option<PathBuf> {
    None
}

/// Windows devuelve el destino como `C:\…`, pero el árbol usa `\\?\C:\…`. No se
/// consulta el disco: el destino puede estar en una red que no responde.
fn con_prefijo(r: PathBuf) -> PathBuf {
    let s = r.to_string_lossy();
    if cfg!(windows) && s.as_bytes().get(1) == Some(&b':') {
        return PathBuf::from(format!(r"\\?\{s}"));
    }
    r
}

/// Quita `.` y `..` sin tocar el disco.
fn plana(r: &Path) -> PathBuf {
    use std::path::Component as C;
    let mut v = PathBuf::new();
    for c in r.components() {
        match c {
            C::ParentDir => {
                v.pop();
            }
            C::CurDir => {}
            c => v.push(c),
        }
    }
    v
}

/// Rutas absolutas que aparecen en un texto de configuración.
#[cfg(any(unix, test))]
fn rutas_en(texto: &str, casa: &Path) -> Vec<PathBuf> {
    let casa = casa.to_string_lossy();
    texto
        .lines()
        .filter(|l| !l.trim_start().starts_with('#'))
        .flat_map(|l| l.split(|c: char| c.is_whitespace() || "\"'=:;<>,()`".contains(c)))
        .map(|t| {
            let t = t
                .replace("${HOME}", &casa)
                .replace("$HOME", &casa)
                .replace("%h", &casa);
            t.strip_prefix("~/")
                .map_or(t.clone(), |r| format!("{casa}/{r}"))
        })
        .filter(|t| t.starts_with('/') && t.len() > 1)
        .map(|t| plana(Path::new(&t)))
        .collect()
}

#[cfg(unix)]
pub(crate) fn del_sistema(casa: Option<&Path>) -> Vec<Referencia> {
    let Some(casa) = casa else { return Vec::new() };
    let mut archivos: Vec<PathBuf> = [
        ".profile",
        ".bashrc",
        ".bash_profile",
        ".zshrc",
        ".zprofile",
        ".zshenv",
        ".config/fish/config.fish",
    ]
    .iter()
    .map(|f| casa.join(f))
    .collect();
    let carpetas: &[&str] = if cfg!(target_os = "macos") {
        &[
            "Library/LaunchAgents",
            "/Library/LaunchAgents",
            "/Library/LaunchDaemons",
        ]
    } else {
        &[
            ".config/autostart",
            ".config/systemd/user",
            ".local/share/applications",
            "/etc/systemd/system",
            "/etc/cron.d",
            "/etc/xdg/autostart",
        ]
    };
    archivos.push("/etc/crontab".into());
    // `join` con una ruta absoluta la deja como está.
    for d in carpetas.iter().map(|d| casa.join(d)) {
        archivos.extend(
            std::fs::read_dir(d)
                .into_iter()
                .flatten()
                .flatten()
                .map(|e| e.path()),
        );
    }
    let mut v = Vec::new();
    for f in archivos {
        // Abrir solo archivos normales y pequeños: una tubería dejaría esperando.
        if !f
            .metadata()
            .is_ok_and(|m| m.is_file() && m.len() <= LIMITE_TEXTO)
        {
            continue;
        }
        let Ok(t) = std::fs::read(&f) else { continue };
        let t = String::from_utf8_lossy(&t);
        // Añadir la carpeta personal al PATH no convierte todo en referencia.
        v.extend(
            rutas_en(&t, casa)
                .into_iter()
                .filter(|r| !casa.starts_with(r))
                .map(|destino| Referencia {
                    destino,
                    origen: f.clone(),
                }),
        );
    }
    v
}

#[cfg(windows)]
pub(crate) fn del_sistema(casa: Option<&Path>) -> Vec<Referencia> {
    use winreg::RegKey;
    use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
    let mut v = Vec::new();
    let mut apunta = |texto: &str, origen: String| {
        v.extend(
            rutas_windows(&expandir(texto))
                .into_iter()
                .map(|d| Referencia {
                    destino: larga(&d),
                    origen: origen.clone().into(),
                }),
        );
    };
    for (raiz, n) in [(HKEY_CURRENT_USER, "HKCU"), (HKEY_LOCAL_MACHINE, "HKLM")] {
        for k in [
            r"Software\Microsoft\Windows\CurrentVersion\Run",
            r"Software\Microsoft\Windows\CurrentVersion\RunOnce",
        ] {
            let Ok(clave) = RegKey::predef(raiz).open_subkey(k) else {
                continue;
            };
            for (nombre, _) in clave.enum_values().flatten() {
                if let Ok(s) = clave.get_value::<String, _>(&nombre) {
                    apunta(&s, format!(r"{n}\…\Run\{nombre}"));
                }
            }
        }
    }
    if let Ok(s) =
        RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey(r"SYSTEM\CurrentControlSet\Services")
    {
        for n in s.enum_keys().flatten() {
            if let Ok(i) = s
                .open_subkey(&n)
                .and_then(|k| k.get_value::<String, _>("ImagePath"))
            {
                apunta(&i, format!("servicio {n}"));
            }
        }
    }
    // Cada tarea es un XML en UTF-16; las de otros usuarios no se dejan leer.
    if let Some(r) = std::env::var_os("SystemRoot") {
        let mut tareas = vec![PathBuf::from(r).join(r"System32\Tasks")];
        while let Some(d) = tareas.pop() {
            for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
                let (p, Ok(m)) = (e.path(), e.metadata()) else {
                    continue;
                };
                if m.is_dir() {
                    tareas.push(p);
                } else if m.len() <= LIMITE_TEXTO {
                    let b = std::fs::read(&p).unwrap_or_default();
                    for o in ordenes_de_tarea(&utf16(&b)) {
                        apunta(&o, p.display().to_string());
                    }
                }
            }
        }
    }
    let mut carpetas: Vec<PathBuf> = Vec::new();
    if let Some(c) = casa {
        carpetas.extend([
            c.join("Desktop"),
            c.join(r"AppData\Roaming\Microsoft\Windows\Start Menu\Programs"),
        ]);
    }
    if let Some(p) = std::env::var_os("ProgramData") {
        carpetas.push(PathBuf::from(p).join(r"Microsoft\Windows\Start Menu\Programs"));
    }
    while let Some(d) = carpetas.pop() {
        for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
            let (p, Ok(m)) = (e.path(), e.metadata()) else {
                continue;
            };
            if m.is_dir() {
                carpetas.push(p);
            } else if p.extension().is_some_and(|x| x.eq_ignore_ascii_case("lnk"))
                && m.len() <= LIMITE_TEXTO
            {
                let b = std::fs::read(&p).unwrap_or_default();
                // Un acceso directo guarda su destino en ANSI y en UTF-16.
                for t in [
                    String::from_utf8_lossy(&b).into_owned(),
                    utf16(&b),
                    utf16(b.get(1..).unwrap_or_default()),
                ] {
                    for r in t
                        .split(|c: char| c.is_control())
                        .filter(|r| r.as_bytes().get(1..3) == Some(br":\"))
                    {
                        v.push(Referencia {
                            destino: larga(Path::new(r)),
                            origen: p.clone(),
                        });
                    }
                }
            }
        }
    }
    v
}

/// El árbol usa rutas con `\\?\`: se comparan igual.
#[cfg(windows)]
pub(crate) fn larga(r: &Path) -> PathBuf {
    r.canonicalize()
        .unwrap_or_else(|_| PathBuf::from(format!(r"\\?\{}", plana(r).display())))
}

#[cfg(windows)]
fn utf16(b: &[u8]) -> String {
    let v: Vec<u16> = b
        .as_chunks::<2>()
        .0
        .iter()
        .map(|x| u16::from_le_bytes(*x))
        .collect();
    String::from_utf16_lossy(&v)
}

#[cfg(windows)]
fn expandir(s: &str) -> String {
    let mut r = s.to_owned();
    for v in [
        "SystemRoot",
        "ProgramFiles",
        "ProgramData",
        "USERPROFILE",
        "LOCALAPPDATA",
        "APPDATA",
    ] {
        if let Ok(x) = std::env::var(v) {
            r = r
                .replace(&format!("%{v}%"), &x)
                .replace(&format!("%{}%", v.to_lowercase()), &x);
        }
    }
    r
}

/// Programas que lanza una tarea programada, según su XML.
#[cfg(any(windows, test))]
fn ordenes_de_tarea(xml: &str) -> Vec<String> {
    let mut v = Vec::new();
    for (abre, cierra) in [
        ("<Command>", "</Command>"),
        ("<WorkingDirectory>", "</WorkingDirectory>"),
    ] {
        let trozos = xml.split(abre).skip(1).filter_map(|r| r.split_once(cierra));
        v.extend(trozos.map(|x| x.0.replace("&quot;", "\"").replace("&amp;", "&")));
    }
    v
}

/// Ejecutable de una orden de Windows, con o sin comillas.
#[cfg(any(windows, test))]
fn rutas_windows(s: &str) -> Vec<PathBuf> {
    let s = s.trim().trim_start_matches(r"\??\");
    if let Some(r) = s.strip_prefix('"') {
        return r
            .split('"')
            .filter(|t| t.as_bytes().get(1) == Some(&b':'))
            .map(PathBuf::from)
            .collect();
    }
    if s.as_bytes().get(1) != Some(&b':') {
        return Vec::new();
    }
    // Sin comillas la ruta puede llevar espacios: acaba en la extensión.
    let fin = s
        .to_ascii_lowercase()
        .find(".exe")
        .or_else(|| s.to_ascii_lowercase().find(".sys"))
        .map_or(s.len(), |i| i + 4);
    vec![PathBuf::from(&s[..fin])]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encuentra_rutas_en_configuraciones() {
        let t = "[Service]\nExecStart=\"/home/ana/app/bin/x\" --cfg=%h/c.toml\nPATH=$HOME/.cargo/bin:/usr/bin\n# /comentario\nsource ~/n/../m/s.sh\n";
        let v = rutas_en(t, Path::new("/home/ana"));
        for r in [
            "/home/ana/app/bin/x",
            "/home/ana/c.toml",
            "/home/ana/.cargo/bin",
            "/home/ana/m/s.sh",
        ] {
            assert!(v.contains(&PathBuf::from(r)), "{r} en {v:?}");
        }
        assert!(!v.contains(&PathBuf::from("/comentario")));
    }

    #[test]
    fn ordenes_de_windows() {
        let r = |s: &str| {
            rutas_windows(s)
                .first()
                .map(|p| p.to_string_lossy().into_owned())
        };
        assert_eq!(
            r(r#""C:\Mis cosas\a.exe" /x"#).as_deref(),
            Some(r"C:\Mis cosas\a.exe")
        );
        assert_eq!(
            r(r"C:\Mis cosas\a.exe -k b").as_deref(),
            Some(r"C:\Mis cosas\a.exe")
        );
        assert_eq!(r("rundll32"), None);
        let t = "<Exec><Command>&quot;C:\\a &amp; b\\c.exe&quot;</Command><Arguments>x</Arguments></Exec>";
        assert_eq!(ordenes_de_tarea(t), ["\"C:\\a & b\\c.exe\""]);
    }
}
