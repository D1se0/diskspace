//! Carpetas de prueba. Todo se crea dentro de un directorio temporal propio,
//! que se elimina al soltarlo; no hay forma de apuntar a otra ruta.

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use tempfile::TempDir;

/// Directorio temporal exclusivo de una prueba.
pub struct Caja {
    dir: TempDir,
}

impl Caja {
    /// Crea una caja vacía.
    ///
    /// # Errors
    /// Si el sistema no permite crear el directorio.
    pub fn nueva() -> io::Result<Self> {
        Ok(Self {
            dir: tempfile::Builder::new()
                .prefix("diskspace-prueba-")
                .tempdir()?,
        })
    }

    /// Ruta de la caja.
    #[must_use]
    pub fn ruta(&self) -> &Path {
        self.dir.path()
    }

    fn dentro(&self, r: impl AsRef<Path>) -> PathBuf {
        let r = r.as_ref();
        assert!(
            r.components()
                .all(|c| matches!(c, std::path::Component::Normal(_))),
            "la ruta de prueba debe ser relativa y sin «..»"
        );
        self.dir.path().join(r)
    }

    /// Crea una carpeta y las que falten.
    ///
    /// # Errors
    /// Los del sistema de archivos.
    pub fn carpeta(&self, r: impl AsRef<Path>) -> io::Result<PathBuf> {
        let p = self.dentro(r);
        fs::create_dir_all(&p)?;
        Ok(p)
    }

    /// Crea un archivo con `n` bytes de contenido.
    ///
    /// # Errors
    /// Los del sistema de archivos.
    pub fn archivo(&self, r: impl AsRef<Path>, n: usize) -> io::Result<PathBuf> {
        let p = self.dentro(r);
        if let Some(d) = p.parent() {
            fs::create_dir_all(d)?;
        }
        let mut f = File::create(&p)?;
        f.write_all(&vec![0xA5; n])?;
        f.sync_all()?;
        Ok(p)
    }

    /// Crea un archivo con ese contenido, y las carpetas que falten.
    ///
    /// # Errors
    /// Los del sistema de archivos.
    pub fn con(&self, r: impl AsRef<Path>, datos: &[u8]) -> io::Result<PathBuf> {
        let p = self.dentro(r);
        if let Some(d) = p.parent() {
            fs::create_dir_all(d)?;
        }
        fs::write(&p, datos)?;
        Ok(p)
    }

    /// Pone la fecha de un archivo esos días atrás.
    ///
    /// # Errors
    /// Los del sistema de archivos.
    pub fn envejecer(&self, r: impl AsRef<Path>, dias: u64) -> io::Result<()> {
        let antes = std::time::SystemTime::now() - std::time::Duration::from_secs(dias * 86_400);
        File::options()
            .write(true)
            .open(self.dentro(r))?
            .set_modified(antes)
    }

    /// Crea un archivo disperso: mide `n` bytes y casi no ocupa.
    ///
    /// # Errors
    /// Los del sistema de archivos.
    pub fn disperso(&self, r: impl AsRef<Path>, n: u64) -> io::Result<PathBuf> {
        let p = self.dentro(r);
        File::create(&p)?.set_len(n)?;
        Ok(p)
    }

    /// Crea otro nombre para el mismo archivo.
    ///
    /// # Errors
    /// Los del sistema de archivos.
    pub fn enlace_duro(&self, de: impl AsRef<Path>, a: impl AsRef<Path>) -> io::Result<()> {
        fs::hard_link(self.dentro(de), self.dentro(a))
    }

    /// Borra un elemento de la caja.
    ///
    /// # Errors
    /// Los del sistema de archivos.
    pub fn quitar(&self, r: impl AsRef<Path>) -> io::Result<()> {
        let p = self.dentro(r);
        if p.is_dir() {
            fs::remove_dir_all(p)
        } else {
            fs::remove_file(p)
        }
    }

    /// Crea un enlace simbólico a carpeta. El destino puede no existir.
    ///
    /// # Errors
    /// Los del sistema de archivos; en Windows puede exigir privilegios.
    pub fn enlace_simbolico(&self, destino: &Path, r: impl AsRef<Path>) -> io::Result<()> {
        #[cfg(unix)]
        return std::os::unix::fs::symlink(destino, self.dentro(r));
        #[cfg(windows)]
        return std::os::windows::fs::symlink_dir(destino, self.dentro(r));
    }

    /// Quita todos los permisos a una carpeta de la caja; `true` los devuelve.
    ///
    /// # Errors
    /// Los del sistema de archivos.
    #[cfg(unix)]
    pub fn permitir(&self, r: impl AsRef<Path>, si: bool) -> io::Result<()> {
        use std::os::unix::fs::PermissionsExt;
        let modo = if si { 0o755 } else { 0o000 };
        fs::set_permissions(self.dentro(r), fs::Permissions::from_mode(modo))
    }
}

/// Ejecuta un programa y devuelve su salida. Para comparar con las
/// herramientas del sistema y probar la terminal.
///
/// # Errors
/// Si no se puede lanzar.
pub fn ejecutar(programa: &str, args: &[&std::ffi::OsStr]) -> io::Result<std::process::Output> {
    std::process::Command::new(programa).args(args).output()
}

/// Deja un programa en marcha, sin salida. Quien lo pide lo termina.
///
/// # Errors
/// Si no se puede lanzar.
pub fn en_marcha(programa: &Path, args: &[&str]) -> io::Result<std::process::Child> {
    std::process::Command::new(programa)
        .args(args)
        .stdout(std::process::Stdio::null())
        .spawn()
}

/// Como [`ejecutar`], con otra carpeta de trabajo y variables de entorno añadidas.
///
/// # Errors
/// Si no se puede lanzar.
pub fn ejecutar_en(
    programa: &str,
    args: &[&str],
    carpeta: &Path,
    entorno: &[(&str, &Path)],
) -> io::Result<std::process::Output> {
    std::process::Command::new(programa)
        .args(args)
        .current_dir(carpeta)
        .envs(entorno.iter().copied())
        .output()
}

/// Proceso que mantiene abierto un archivo hasta que se suelta.
pub struct Abierto(std::process::Child);

impl Drop for Abierto {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// Lanza otro proceso con el archivo abierto como entrada.
///
/// # Errors
/// Si no se puede abrir o lanzar.
pub fn mantener_abierto(f: &Path) -> io::Result<Abierto> {
    let mut c = if cfg!(windows) {
        // `timeout` rechaza una entrada redirigida; `ping` la ignora.
        let mut c = std::process::Command::new("ping");
        c.args(["-n", "60", "127.0.0.1"])
            .stdout(std::process::Stdio::null());
        c
    } else {
        let mut c = std::process::Command::new("sleep");
        c.arg("60");
        c
    };
    c.stdin(File::open(f)?).spawn().map(Abierto)
}

/// Crea `total` archivos repartidos de forma reproducible dentro de `destino`,
/// que debe no existir. Unos 20 por carpeta, tamaños de 0 a 8 KB.
///
/// # Errors
/// Si `destino` ya existe o falla el sistema de archivos.
pub fn sintetico(destino: &Path, total: u32) -> io::Result<()> {
    use rayon::prelude::*;
    fs::create_dir(destino)?;
    let carpetas = total.div_ceil(20);
    (0..carpetas).into_par_iter().try_for_each(|c| {
        let d = destino
            .join(format!("zona-{}", c % 12))
            .join(format!("proyecto-{}", c / 12 % 80))
            .join(format!("modulo-{c}"));
        fs::create_dir_all(&d)?;
        for i in 0..20.min(total - c * 20) {
            let n = c.wrapping_mul(2_654_435_761).wrapping_add(i * 977) % 8192;
            let n = if i % 3 == 0 { n } else { n % 600 };
            File::create(d.join(format!("archivo-{i}.dat")))?.write_all(&vec![0x5A; n as usize])?;
        }
        Ok(())
    })
}
