//! Qué procesos tienen abierto algo. Consulta, y si la persona lo pide, avisa a un
//! programa con ventana de que se cierre. Nunca lo fuerza.

use std::path::{Path, PathBuf};

/// Respuesta sobre una carpeta o archivo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Uso {
    /// No he visto a nadie usándolo. `sin_mirar` procesos no se dejan consultar.
    Libre {
        /// Procesos que no se han podido consultar.
        sin_mirar: u32,
    },
    /// Lo usa este programa.
    Abierto(String),
    /// No se ha podido comprobar.
    NoSe,
}

/// Un programa que tiene abierto algo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Quien {
    /// Número del proceso; 0 si no hace falta.
    pub pid: u32,
    /// Nombre visible.
    pub nombre: String,
    /// Tiene ventana propia y no es del sistema: se le puede pedir que se cierre.
    pub cerrable: bool,
}

/// Lista de archivos de una carpeta, o `None` si hay más del máximo pedido.
pub type Archivos<'a> = &'a dyn Fn(usize) -> Option<Vec<PathBuf>>;

#[cfg(target_os = "linux")]
mod so {
    use super::*;

    /// Foto de lo que hay abierto en este momento.
    #[derive(Debug, Default)]
    pub struct Procesos {
        /// Ordenadas: lo que cuelga de una carpeta queda junto.
        abiertas: Vec<(PathBuf, String)>,
        sin_mirar: u32,
    }

    impl Procesos {
        /// Lee `/proc`.
        #[must_use]
        pub fn tomar() -> Self {
            let mut p = Self::default();
            let yo = std::process::id().to_string();
            for e in std::fs::read_dir("/proc").into_iter().flatten().flatten() {
                let pid = e.file_name();
                let Some(pid) = pid
                    .to_str()
                    .filter(|s| s.bytes().all(|b| b.is_ascii_digit()) && *s != yo)
                else {
                    continue;
                };
                let dir = e.path();
                let nombre = std::fs::read_to_string(dir.join("comm"))
                    .map_or_else(|_| pid.to_owned(), |s| s.trim().to_owned());
                let mut apunta = |r: PathBuf| {
                    if r.is_absolute() {
                        p.abiertas.push((r, nombre.clone()));
                    }
                };
                match std::fs::read_dir(dir.join("fd")) {
                    Ok(fds) => fds
                        .flatten()
                        .filter_map(|f| std::fs::read_link(f.path()).ok())
                        .for_each(&mut apunta),
                    // Si ya terminó no cuenta; si no deja mirar, sí.
                    Err(x) if x.kind() == std::io::ErrorKind::PermissionDenied => p.sin_mirar += 1,
                    Err(_) => continue,
                }
                for f in ["cwd", "exe"] {
                    std::fs::read_link(dir.join(f))
                        .into_iter()
                        .for_each(&mut apunta);
                }
                if let Ok(m) = std::fs::read_to_string(dir.join("maps")) {
                    let mut antes = "";
                    for r in m.lines().filter_map(|l| l.find('/').map(|i| &l[i..])) {
                        if r != antes {
                            apunta(r.into());
                            antes = r;
                        }
                    }
                }
            }
            // La memoria de intercambio la usa el núcleo: no sale en ningún proceso.
            let swaps = std::fs::read_to_string("/proc/swaps").unwrap_or_default();
            for r in swaps
                .lines()
                .skip(1)
                .filter_map(|l| l.split_whitespace().next())
            {
                p.abiertas.push((r.into(), "swap".into()));
            }
            p.abiertas.sort();
            p.abiertas.dedup();
            p
        }

        /// ¿Alguien usa esto o algo de dentro?
        #[must_use]
        pub fn usa(&self, ruta: &Path, _: Archivos<'_>) -> Uso {
            let i = self.abiertas.partition_point(|x| x.0.as_path() < ruta);
            match self.abiertas.get(i).filter(|x| x.0.starts_with(ruta)) {
                Some(x) => Uso::Abierto(x.1.clone()),
                None => Uso::Libre {
                    sin_mirar: self.sin_mirar,
                },
            }
        }

        /// Todos los que usan esto o algo de dentro.
        #[must_use]
        pub fn quienes(&self, ruta: &Path, _: Archivos<'_>) -> Vec<Quien> {
            let i = self.abiertas.partition_point(|x| x.0.as_path() < ruta);
            let mut v: Vec<Quien> = self.abiertas[i..]
                .iter()
                .take_while(|x| x.0.starts_with(ruta))
                .map(|x| Quien {
                    pid: 0,
                    nombre: x.1.clone(),
                    cerrable: false,
                })
                .collect();
            v.sort_by(|a, b| a.nombre.cmp(&b.nombre));
            v.dedup();
            v
        }
    }

    /// Aquí una señal cierra sin preguntar si hay algo sin guardar: no se envía.
    pub fn pedir_cierre(_: &[Quien]) {}
}

#[cfg(windows)]
#[allow(unsafe_code)]
mod so {
    use super::*;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Foundation::{HWND, LPARAM};
    use windows_sys::Win32::System::RestartManager as rm;
    use windows_sys::Win32::UI::WindowsAndMessaging as ui;
    use windows_sys::core::BOOL;

    /// Restart Manager trabaja por archivos: más allá de esto tarda demasiado.
    const MAXIMO: usize = 4000;

    /// Consulta a Restart Manager.
    #[derive(Debug, Default)]
    pub struct Procesos;

    impl Procesos {
        /// No necesita preparación.
        #[must_use]
        pub fn tomar() -> Self {
            Self
        }

        /// ¿Alguien usa alguno de estos archivos?
        #[must_use]
        pub fn usa(&self, _: &Path, archivos: Archivos<'_>) -> Uso {
            match archivos(MAXIMO) {
                Some(l) => preguntar(&l),
                None => Uso::NoSe,
            }
        }

        /// Todos los que usan alguno de estos archivos.
        #[must_use]
        pub fn quienes(&self, _: &Path, archivos: Archivos<'_>) -> Vec<Quien> {
            let Some((infos, _)) = archivos(MAXIMO)
                .filter(|l| !l.is_empty())
                .and_then(|l| listar(&l))
            else {
                return Vec::new();
            };
            let ventanas = ventanas();
            infos
                .iter()
                .map(|i| {
                    let pid = i.Process.dwProcessId;
                    let del_sistema = matches!(
                        i.ApplicationType,
                        rm::RmService | rm::RmExplorer | rm::RmCritical
                    );
                    Quien {
                        pid,
                        nombre: nombre(i),
                        cerrable: !del_sistema && ventanas.iter().any(|v| v.1 == pid),
                    }
                })
                .collect()
        }
    }

    /// Ventanas principales a la vista y el proceso de cada una.
    fn ventanas() -> Vec<(HWND, u32)> {
        unsafe extern "system" fn apunta(h: HWND, v: LPARAM) -> BOOL {
            // SAFETY: `v` es el vector de abajo, que vive mientras dura la llamada.
            let v = unsafe { &mut *(v as *mut Vec<(HWND, u32)>) };
            let mut pid = 0;
            // SAFETY: `h` lo acaba de dar el sistema y `pid` es válido.
            unsafe {
                if ui::IsWindowVisible(h) != 0 && ui::GetWindow(h, ui::GW_OWNER).is_null() {
                    ui::GetWindowThreadProcessId(h, &raw mut pid);
                    v.push((h, pid));
                }
            }
            1
        }
        let mut v: Vec<(HWND, u32)> = Vec::new();
        // SAFETY: la función no guarda el puntero después de volver.
        unsafe { ui::EnumWindows(Some(apunta), (&raw mut v) as LPARAM) };
        v
    }

    /// Lo mismo que pulsar la X de sus ventanas: el programa puede preguntar si se
    /// guarda, o negarse. Solo a los marcados como `cerrable`.
    pub fn pedir_cierre(a: &[Quien]) {
        for (h, pid) in ventanas() {
            if a.iter().any(|q| q.cerrable && q.pid == pid) {
                // SAFETY: si la ventana ya no existe, la llamada falla sin más.
                unsafe { ui::PostMessageW(h, ui::WM_CLOSE, 0, 0) };
            }
        }
    }

    fn nombre(i: &rm::RM_PROCESS_INFO) -> String {
        let n = i.strAppName.iter().position(|c| *c == 0);
        String::from_utf16_lossy(&i.strAppName[..n.unwrap_or(i.strAppName.len())])
    }

    fn preguntar(archivos: &[PathBuf]) -> Uso {
        if archivos.is_empty() {
            return Uso::Libre { sin_mirar: 0 };
        }
        match listar(archivos) {
            None => Uso::NoSe,
            Some((v, lleno)) => match v.first() {
                Some(i) => Uso::Abierto(nombre(i)),
                None if lleno => Uso::Abierto(String::new()),
                None => Uso::Libre { sin_mirar: 0 },
            },
        }
    }

    /// Los procesos que usan estos archivos, sin contar este, y si hay más.
    fn listar(archivos: &[PathBuf]) -> Option<(Vec<rm::RM_PROCESS_INFO>, bool)> {
        let anchas: Vec<Vec<u16>> = archivos
            .iter()
            // Restart Manager no entiende el prefijo `\\?\`.
            .map(|p| p.to_string_lossy().trim_start_matches(r"\\?\").to_owned())
            .map(|s| std::ffi::OsStr::new(&s).encode_wide().chain([0]).collect())
            .collect();
        let punteros: Vec<*const u16> = anchas.iter().map(|a| a.as_ptr()).collect();
        let mut sesion = 0u32;
        let mut clave = [0u16; rm::CCH_RM_SESSION_KEY as usize + 1];
        // SAFETY: `clave` tiene el tamaño que exige la documentación.
        if unsafe { rm::RmStartSession(&raw mut sesion, 0, clave.as_mut_ptr()) } != 0 {
            return None;
        }
        let mut infos = vec![rm::RM_PROCESS_INFO::default(); 64];
        let (mut hacen_falta, mut hay, mut motivo) = (0u32, infos.len() as u32, 0u32);
        // SAFETY: los punteros señalan cadenas terminadas en nulo que viven hasta
        // el final de la función; `hay` indica la capacidad real de `infos`.
        let r = unsafe {
            let n = punteros.len() as u32;
            match rm::RmRegisterResources(
                sesion,
                n,
                punteros.as_ptr(),
                0,
                std::ptr::null(),
                0,
                std::ptr::null(),
            ) {
                0 => rm::RmGetList(
                    sesion,
                    &raw mut hacen_falta,
                    &raw mut hay,
                    infos.as_mut_ptr(),
                    &raw mut motivo,
                ),
                e => e,
            }
        };
        // SAFETY: la sesión se abrió arriba y no se vuelve a usar.
        unsafe { rm::RmEndSession(sesion) };
        // ERROR_MORE_DATA: hay más procesos que huecos, así que está en uso.
        let lleno = r == windows_sys::Win32::Foundation::ERROR_MORE_DATA;
        if r != 0 && !lleno {
            return None;
        }
        infos.truncate(hay as usize);
        let yo = std::process::id();
        infos.retain(|i| i.Process.dwProcessId != yo);
        Some((infos, lleno))
    }
}

#[cfg(target_os = "macos")]
mod so {
    use super::*;

    /// Sin implementar con `libproc` hasta poder probarlo en un Mac.
    #[derive(Debug, Default)]
    pub struct Procesos;

    impl Procesos {
        /// No consulta nada.
        #[must_use]
        pub fn tomar() -> Self {
            Self
        }

        /// Siempre «no lo sé»: así nada se propone sin comprobarlo.
        #[must_use]
        pub fn usa(&self, _: &Path, _: Archivos<'_>) -> Uso {
            Uso::NoSe
        }

        /// No se puede saber.
        #[must_use]
        pub fn quienes(&self, _: &Path, _: Archivos<'_>) -> Vec<Quien> {
            Vec::new()
        }
    }

    /// Sin saber quién es, no se le pide nada a nadie.
    pub fn pedir_cierre(_: &[Quien]) {}
}

pub use so::{Procesos, pedir_cierre};

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use diskspace_pruebas::Caja;
    use std::time::Instant;

    /// Un archivo que otro proceso tiene abierto se detecta; al soltarlo, no.
    #[test]
    fn detecta_archivos_abiertos_por_otros() {
        let c = Caja::nueva().unwrap();
        let v: Vec<PathBuf> = (0..2000)
            .map(|i| c.archivo(format!("n/{i}"), 1).unwrap())
            .collect();
        let p = Procesos::tomar();
        let ver = || {
            let t = Instant::now();
            let r = p.usa(c.ruta(), &|_| Some(v.clone()));
            eprintln!("Restart Manager, {} archivos: {:?}", v.len(), t.elapsed());
            r
        };
        assert_eq!(ver(), Uso::Libre { sin_mirar: 0 });
        let hijo = diskspace_pruebas::mantener_abierto(&v[1234]).unwrap();
        let abierto = ver();
        drop(hijo);
        assert!(matches!(abierto, Uso::Abierto(_)), "{abierto:?}");
        assert_eq!(ver(), Uso::Libre { sin_mirar: 0 });
        assert_eq!(p.usa(c.ruta(), &|_| None), Uso::NoSe);
    }

    /// Un programa en marcha cuenta como abierto, y sin ventana no se le pide nada.
    #[test]
    fn detecta_un_programa_en_marcha() {
        let c = Caja::nueva().unwrap();
        let exe = c.archivo("p/prueba.exe", 1).unwrap();
        let ping = std::env::var("SystemRoot").unwrap() + r"\System32\ping.exe";
        std::fs::write(&exe, std::fs::read(ping).unwrap()).unwrap();
        let mut hijo = std::process::Command::new(&exe)
            .args(["-n", "30", "127.0.0.1"])
            .stdout(std::process::Stdio::null())
            .spawn()
            .unwrap();
        let q = Procesos::tomar().quienes(c.ruta(), &|_| Some(vec![exe.clone()]));
        pedir_cierre(&q);
        let sigue = hijo.try_wait().unwrap().is_none();
        hijo.kill().unwrap();
        hijo.wait().unwrap();
        assert!(q.iter().any(|x| x.pid == hijo.id() && !x.cerrable), "{q:?}");
        assert!(sigue, "sin ventana no se cierra");
    }
}
