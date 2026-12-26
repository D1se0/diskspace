//! Lista de protección absoluta. Está por encima de cualquier regla y no se
//! puede desactivar. Ante la duda, protege.

use crate::camino::{Contexto, So};
use diskspace_core::Textos;
use std::path::Path;

/// Por qué algo está protegido.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum Motivo {
    Raiz,
    Personal,
    OtroUsuario,
    Sistema,
    Secreto,
    Navegador,
    Correo,
    Fotos,
    Git,
    Propia,
    SinResolver,
}

impl Motivo {
    /// Explicación para la ficha.
    #[must_use]
    pub fn textos(self) -> Textos {
        let (es, en) = match self {
            Self::Raiz => ("Es la raíz de un volumen.", "It is the root of a volume."),
            Self::Personal => (
                "Es tu carpeta personal completa.",
                "It is your whole home folder.",
            ),
            Self::OtroUsuario => (
                "Es de otra persona que usa este equipo.",
                "It belongs to someone else who uses this computer.",
            ),
            Self::Sistema => (
                "Lo necesita el sistema operativo o un programa instalado.",
                "The operating system or an installed program needs it.",
            ),
            Self::Secreto => (
                "Guarda claves o contraseñas.",
                "It holds keys or passwords.",
            ),
            Self::Navegador => (
                "Es un perfil de navegador: marcadores, contraseñas y sesiones.",
                "It is a browser profile: bookmarks, passwords and sessions.",
            ),
            Self::Correo => ("Guarda correo.", "It holds mail."),
            Self::Fotos => (
                "Es el interior de una biblioteca de fotos.",
                "It is the inside of a photo library.",
            ),
            Self::Git => (
                "Es el historial de un repositorio Git.",
                "It is the history of a Git repository.",
            ),
            Self::Propia => ("Son los datos de Diskspace.", "It is Diskspace's own data."),
            Self::SinResolver => (
                "No he podido averiguar su ubicación real.",
                "I could not work out its real location.",
            ),
        };
        Textos {
            es: es.into(),
            en: en.into(),
        }
    }
}

const SISTEMA_LINUX: &[&str] = &[
    "usr",
    "bin",
    "sbin",
    "lib",
    "lib32",
    "lib64",
    "libx32",
    "boot",
    "etc",
    "opt",
    "proc",
    "sys",
    "dev",
    "run",
    "root",
    "snap",
    "nix",
    "swap",
    "swapfile",
    "swap.img",
    "lost+found",
    "vmlinuz",
    "vmlinuz.old",
    "initrd.img",
    "initrd.img.old",
];
const SISTEMA_MAC: &[&str] = &[
    "system",
    "library",
    "usr",
    "bin",
    "sbin",
    "private",
    "etc",
    "var",
    "applications",
    "cores",
    "opt",
    "nix",
];
const SISTEMA_WINDOWS: &[&str] = &[
    "windows",
    "windows.old",
    "program files",
    "program files (x86)",
    "programdata",
    "recovery",
    "boot",
    "efi",
    "system volume information",
    "$winreagent",
    "pagefile.sys",
    "swapfile.sys",
    "hiberfil.sys",
    "bootmgr",
    "bootnxt",
    "dumpstack.log",
    "dumpstack.log.tmp",
    "perflogs",
    // Enlaces de compatibilidad con versiones antiguas.
    "documents and settings",
    "archivos de programa",
];
/// Lo único de `/var` que alguna regla puede reconocer. El resto, protegido.
const VAR_CONOCIDO: &[&[&str]] = &[
    &["cache", "apt", "archives"],
    &["cache", "pacman", "pkg"],
    &["cache", "dnf"],
    &["cache", "zypp"],
    &["log", "journal"],
    &["lib", "systemd", "coredump"],
];

/// Nombres protegidos en cualquier sitio.
const SECRETOS: &[&str] = &[
    ".ssh",
    ".gnupg",
    ".gpg",
    ".pki",
    ".aws",
    ".azure",
    ".kube",
    ".password-store",
    "keyrings",
    "kwalletd",
    "keychains",
    ".bitcoin",
    ".ethereum",
    ".electrum",
    ".monero",
    "bitwarden",
    "1password",
    "keepassxc",
    "id_rsa",
    "id_ed25519",
    "id_ecdsa",
    "id_dsa",
    "wallet.dat",
    ".netrc",
    ".git-credentials",
];
const EXT_SECRETAS: &[&str] = &[
    "kdbx",
    "kdb",
    "keychain-db",
    "keychain",
    "agilekeychain",
    "opvault",
    "gpg",
    "p12",
    "pfx",
    "ppk",
];
const EXT_CORREO: &[&str] = &["pst", "ost", "mbox"];
const CORREO: &[&str] = &[".thunderbird", "thunderbird", ".evolution", "evolution"];
/// Últimos dos componentes de almacenes de credenciales de Windows.
const CREDENCIALES_WINDOWS: &[&str] = &[
    "credentials",
    "protect",
    "vault",
    "crypto",
    "systemcertificates",
];

/// Perfiles de navegador: secuencias de componentes.
const NAVEGADORES: &[&[&str]] = &[
    &[".mozilla"],
    &["firefox", "profiles"],
    &["application support", "firefox"],
    &[".config", "google-chrome"],
    &[".config", "chromium"],
    &[".config", "bravesoftware"],
    &[".config", "microsoft-edge"],
    &[".config", "vivaldi"],
    &[".config", "opera"],
    &["google", "chrome", "user data"],
    &["chromium", "user data"],
    &["microsoft", "edge", "user data"],
    &["brave-browser", "user data"],
    &["application support", "google", "chrome"],
    &["application support", "chromium"],
    &["application support", "bravesoftware"],
    &["application support", "microsoft edge"],
    &["library", "safari"],
    &["org.mozilla.firefox", ".mozilla"],
    &["opera software"],
];
/// Lo único que se puede tocar dentro de un perfil.
const CACHES_NAVEGADOR: &[&str] = &[
    "cache",
    "cache2",
    "code cache",
    "gpucache",
    "shadercache",
    "grshadercache",
];

fn contiene(ruta: &[String], sec: &[&str]) -> Option<usize> {
    ruta.windows(sec.len())
        .position(|v| v.iter().zip(sec).all(|(a, b)| a.eq_ignore_ascii_case(b)))
        .map(|p| p + sec.len())
}

fn extension(n: &str) -> Option<&str> {
    n.rsplit_once('.')
        .filter(|(b, _)| !b.is_empty())
        .map(|(_, e)| e)
}

/// Comprueba solo un nombre. Rápido: se usa con cada elemento del disco.
#[must_use]
pub fn por_nombre(nombre: &str) -> Option<Motivo> {
    let es = |l: &[&str]| l.iter().any(|x| nombre.eq_ignore_ascii_case(x));
    if nombre.eq_ignore_ascii_case(".git") {
        return Some(Motivo::Git);
    }
    if es(SECRETOS) {
        return Some(Motivo::Secreto);
    }
    if es(CORREO) {
        return Some(Motivo::Correo);
    }
    if nombre.starts_with("app.diskspace.desktop") {
        return Some(Motivo::Propia);
    }
    let e = extension(nombre)?;
    let es = |l: &[&str]| l.iter().any(|x| e.eq_ignore_ascii_case(x));
    if es(EXT_SECRETAS) {
        Some(Motivo::Secreto)
    } else if es(EXT_CORREO) {
        Some(Motivo::Correo)
    } else if es(&["photoslibrary", "aplibrary"]) {
        Some(Motivo::Fotos)
    } else {
        None
    }
}

/// Nombres que solo están protegidos según dónde estén: obligan a mirar la ruta.
pub(crate) fn sospechosa(nombre: &str) -> bool {
    NAVEGADORES
        .iter()
        .filter_map(|s| s.last())
        .any(|x| nombre.eq_ignore_ascii_case(x))
        || CREDENCIALES_WINDOWS.contains(&nombre)
        || matches!(nombre, "mail" | "messages" | "outlook")
}

/// Comprueba una ruta ya normalizada. `None` significa «fuera de lo protegido».
#[must_use]
pub fn protegida(ruta: &[String], c: &Contexto) -> Option<Motivo> {
    let windows = c.so == So::Windows;
    if ruta.len() <= usize::from(windows) {
        return Some(Motivo::Raiz);
    }
    // La carpeta personal y todas las que la contienen.
    if c.personal.starts_with(ruta) {
        return Some(Motivo::Personal);
    }
    if let Some(m) = ruta.iter().find_map(|p| por_nombre(p)) {
        return Some(m);
    }
    for sec in NAVEGADORES {
        if let Some(fin) = contiene(ruta, sec) {
            let cache = ruta[fin..]
                .iter()
                .any(|p| CACHES_NAVEGADOR.iter().any(|x| p.eq_ignore_ascii_case(x)));
            return (!cache).then_some(Motivo::Navegador);
        }
    }
    if ruta.starts_with(&c.personal) {
        let dentro = &ruta[c.personal.len()..];
        let es = |i: usize, s: &str| dentro.get(i).is_some_and(|x| x == s);
        if c.so == So::MacOs
            && es(0, "library")
            && (es(1, "mail") || es(1, "messages") || es(1, "keychains"))
        {
            return Some(if es(1, "mail") || es(1, "messages") {
                Motivo::Correo
            } else {
                Motivo::Secreto
            });
        }
        if windows && es(0, "appdata") && es(2, "microsoft") {
            if dentro
                .get(3)
                .is_some_and(|x| CREDENCIALES_WINDOWS.contains(&x.as_str()))
            {
                return Some(Motivo::Secreto);
            }
            if es(3, "outlook") {
                return Some(Motivo::Correo);
            }
        }
        if windows && dentro.len() == 1 && dentro[0].starts_with("ntuser.dat") {
            return Some(Motivo::Sistema);
        }
        return None;
    }
    sistema(ruta, c)
}

/// Fuera de la carpeta personal.
fn sistema(ruta: &[String], c: &Contexto) -> Option<Motivo> {
    let r = &ruta[usize::from(c.so == So::Windows)..];
    let primero = r.first()?.as_str();
    // Carpetas personales de otras personas.
    if c.personal.len() > 1
        && ruta.starts_with(&c.personal[..c.personal.len() - 1])
        && !matches!(ruta[c.personal.len() - 1].as_str(), "public" | "shared")
    {
        return Some(Motivo::OtroUsuario);
    }
    let lista = match c.so {
        So::Linux => SISTEMA_LINUX,
        So::MacOs => SISTEMA_MAC,
        So::Windows => SISTEMA_WINDOWS,
    };
    if lista.contains(&primero) {
        return Some(Motivo::Sistema);
    }
    if c.so == So::Linux && primero == "var" {
        let conocido = VAR_CONOCIDO
            .iter()
            .any(|k| r.len() > k.len() && r[1..].iter().zip(*k).all(|(a, b)| a == b));
        return (!conocido).then_some(Motivo::Sistema);
    }
    None
}

/// Resuelve la ruta real en el disco y la comprueba. Si no se puede resolver,
/// se trata como protegida.
#[must_use]
pub fn protegida_real(ruta: &Path, c: &Contexto) -> Option<Motivo> {
    // Se miran las dos: un enlace puede estar en un sitio protegido o llevar a él.
    let pedida = std::path::absolute(ruta).ok();
    let real = std::fs::canonicalize(ruta).ok();
    let (Some(pedida), Some(real)) = (pedida, real) else {
        return Some(Motivo::SinResolver);
    };
    [pedida, real]
        .iter()
        .find_map(|r| protegida(&c.so.partes(&r.to_string_lossy()), c))
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn linux() -> Contexto {
        Contexto::habitual(So::Linux, "/home/ana")
    }
    fn mac() -> Contexto {
        Contexto::habitual(So::MacOs, "/Users/ana")
    }
    fn windows() -> Contexto {
        Contexto::habitual(So::Windows, r"C:\Users\ana")
    }
    fn ver(c: &Contexto, r: &str) -> Option<Motivo> {
        protegida(&c.so.partes(r), c)
    }

    #[test]
    fn lista_absoluta() {
        for r in [
            "/",
            "/home",
            "/home/ana",
            "/home/luis/fotos",
            "/usr/lib/x",
            "/etc/passwd",
            "/boot",
            "/swapfile",
            "/lost+found",
            "/var/lib/dpkg",
            "/home/ana/.ssh/config",
            "/home/ana/p/.git",
            "/home/ana/p/.git/objects/aa",
            "/home/ana/.config/google-chrome/Default/History",
            "/home/ana/.mozilla/firefox/x",
            "/home/ana/claves.kdbx",
            "/home/ana/.local/share/keyrings",
            "/home/ana/.thunderbird/x",
            "/home/ana/.local/share/app.diskspace.desktop/x",
            "/home/ana/../../etc/shadow",
            "/home/ana/docs/../../ana",
        ] {
            assert!(ver(&linux(), r).is_some(), "{r}");
        }
        for r in [
            r"C:\",
            r"D:\",
            r"C:\Users",
            r"C:\Users\ana",
            r"c:\USERS\Luis\x",
            r"C:\Windows\Temp",
            r"\\?\C:\Windows\System32",
            r"C:\WINDOWS.\x",
            r"C:\Users\ana\..\..\Windows",
            r"C:/Program Files/x",
            r"C:\Users\ana\AppData\Local\Google\Chrome\User Data\Default\Login Data",
            r"C:\Users\ana\AppData\Roaming\Microsoft\Credentials\x",
            r"C:\Users\ana\Documents\correo.PST",
            r"C:\pagefile.sys",
            r"C:\Users\ana\NTUSER.DAT",
            r"C:\Windows\WinSxS\x",
            r"C:\Windows\Installer\x.msi",
        ] {
            assert!(ver(&windows(), r).is_some(), "{r}");
        }
        for r in [
            "/System/x",
            "/Applications/A.app",
            "/Users/ana/Library/Keychains/x",
            "/Users/ana/Library/Mail/V10",
            "/Users/ana/Pictures/Fotos.photoslibrary/originals/a.heic",
            "/users/ANA/library/KEYCHAINS",
            "/Users/ana/Library/Safari/History.db",
        ] {
            assert!(ver(&mac(), r).is_some(), "{r}");
        }
    }

    #[test]
    fn lo_corriente_no_esta_protegido() {
        for r in [
            "/home/ana/fotos/a.jpg",
            "/home/ana/.npm/_cacache",
            "/home/ana/p/target",
            "/var/cache/apt/archives/x.deb",
            "/datos/video.mkv",
            "/home/ana/.gitignore",
            "/home/ana/.config/google-chrome/Default/Cache/x",
        ] {
            assert_eq!(ver(&linux(), r), None, "{r}");
        }
        for r in [
            r"C:\Users\ana\AppData\Local\Temp\x",
            r"D:\Juegos\x",
            r"C:\Users\ana\AppData\Local\Google\Chrome\User Data\Default\Cache\f",
        ] {
            assert_eq!(ver(&windows(), r), None, "{r}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn un_enlace_no_esquiva_la_proteccion() {
        let c = &Contexto::habitual(So::actual(), "/home/ana");
        let caja = diskspace_pruebas::Caja::nueva().unwrap();
        caja.enlace_simbolico(Path::new("/etc"), "inocente")
            .unwrap();
        caja.archivo("a.txt", 1).unwrap();
        assert_eq!(
            protegida_real(&caja.ruta().join("inocente"), c),
            Some(Motivo::Sistema)
        );
        assert_eq!(
            protegida_real(&caja.ruta().join("no-existe"), c),
            Some(Motivo::SinResolver)
        );
        assert_eq!(protegida_real(&caja.ruta().join("a.txt"), c), None);
    }

    #[cfg(windows)]
    #[test]
    fn un_nombre_corto_no_esquiva_la_proteccion() {
        for r in [
            r"C:\PROGRA~1",
            r"\\?\C:\Windows",
            r"C:\Windows\.\System32\..\Temp",
        ] {
            if Path::new(r).exists() {
                assert!(protegida_real(Path::new(r), &windows()).is_some(), "{r}");
            }
        }
    }

    fn componente() -> impl Strategy<Value = String> {
        prop_oneof![
            "[a-zA-Z0-9 _.-]{1,12}",
            prop::sample::select(vec![
                "usr",
                "etc",
                "home",
                "ana",
                "var",
                "lib",
                ".ssh",
                ".git",
                "Windows",
                "Users",
                "Library",
                "Mail",
                "target",
                "node_modules",
                "..",
                "."
            ])
            .prop_map(String::from),
        ]
    }

    proptest! {
        /// Nada que cuelgue de algo protegido queda libre, salvo lo que otra
        /// parte de la lista permite de forma expresa.
        #[test]
        fn lo_de_dentro_sigue_protegido(ruta in prop::collection::vec(componente(), 1..6), mas in prop::collection::vec("[a-z]{1,8}", 1..4)) {
            for (c, raiz) in [(linux(), "/"), (mac(), "/"), (windows(), r"C:\")] {
                let sep = if c.so == So::Windows { "\\" } else { "/" };
                let r = format!("{raiz}{}", ruta.join(sep));
                let antes = ver(&c, &r);
                // Contener algo protegido no protege a los hermanos.
                if matches!(antes, None | Some(Motivo::Raiz | Motivo::Personal)) { continue; }
                let dentro = format!("{r}{sep}{}", mas.join(sep));
                let p = c.so.partes(&dentro);
                let excepcion = CACHES_NAVEGADOR.iter().any(|x| p.iter().any(|y| y == x)) || p.first().is_some_and(|x| x == "var");
                prop_assert!(excepcion || ver(&c, &dentro).is_some(), "{} -> {}", r, dentro);
            }
        }

        /// Escribir la ruta de otra forma no cambia el resultado.
        #[test]
        fn las_variantes_dan_lo_mismo(ruta in prop::collection::vec("[a-zA-Z.]{1,10}", 1..6)) {
            let w = windows();
            let r = format!(r"C:\{}", ruta.join(r"\"));
            let base = ver(&w, &r);
            prop_assert_eq!(base, ver(&w, &r.to_uppercase()));
            prop_assert_eq!(base, ver(&w, &format!(r"\\?\{r}")));
            prop_assert_eq!(base, ver(&w, &r.replace('\\', "/")));
            prop_assert_eq!(base, ver(&w, &format!(r"{r}\x\..")));
        }
    }
}
