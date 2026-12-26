#![allow(unsafe_code)]
use crate::{Entrada, Espacio, Identidad, Tipo, Volumen};
use std::borrow::Cow;
use std::ffi::{OsStr, OsString};
use std::fs::{File, OpenOptions};
use std::io;
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::io::AsRawHandle;
use std::path::Path;
use windows_sys::Win32::Foundation::{ERROR_NO_MORE_FILES, GetLastError, SetLastError};
use windows_sys::Win32::Storage::FileSystem as w;

/// 1601 → 1970, en segundos.
const EPOCA: i64 = 11_644_473_600;

fn ancha(p: &Path) -> Vec<u16> {
    p.as_os_str().encode_wide().chain([0]).collect()
}

/// Una barra final significa «entra aquí aunque sea un punto de montaje». Solo la
/// lleva la raíz pedida por el usuario; las rutas del recorrido, nunca.
fn entra(ruta: &Path) -> bool {
    ruta.as_os_str().as_encoded_bytes().last() == Some(&b'\\')
}

/// Abre sin seguir enlaces y sin impedir nada a otros programas.
fn abrir(ruta: &Path, acceso: u32) -> io::Result<File> {
    let sin_seguir = if entra(ruta) {
        0
    } else {
        w::FILE_FLAG_OPEN_REPARSE_POINT
    };
    OpenOptions::new()
        .access_mode(acceso)
        .share_mode(w::FILE_SHARE_READ | w::FILE_SHARE_WRITE | w::FILE_SHARE_DELETE)
        .custom_flags(w::FILE_FLAG_BACKUP_SEMANTICS | sin_seguir)
        .open(ruta)
}

/// Enlace simbólico, junction o cualquier punto que represente a otro nombre.
/// `0x2000_0000` es el bit «name surrogate» que documenta Microsoft.
fn sustituye_nombre(atributos: u32, etiqueta: u32) -> bool {
    atributos & w::FILE_ATTRIBUTE_REPARSE_POINT != 0 && etiqueta & 0x2000_0000 != 0
}

const EN_NUBE: u32 = w::FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS
    | w::FILE_ATTRIBUTE_RECALL_ON_OPEN
    | w::FILE_ATTRIBUTE_OFFLINE;

/// Listar no dice cuántos nombres tiene un archivo, y preguntarlo exige abrirlo
/// (solo atributos). Se hace desde este tamaño: son pocos y suman casi todo.
const GRANDE: u64 = 1 << 20;

/// Datos comunes a las dos formas de listar.
struct Bruto {
    nombre: OsString,
    atributos: u32,
    etiqueta: u32,
    logico: i64,
    reservado: i64,
    fecha: i64,
    id: Identidad,
}

fn entrada(b: Bruto, carpeta: &Path) -> Entrada {
    let Bruto {
        nombre,
        atributos,
        etiqueta,
        logico,
        reservado,
        fecha,
        id,
    } = b;
    let tipo = if sustituye_nombre(atributos, etiqueta) {
        Tipo::Enlace
    } else if atributos & w::FILE_ATTRIBUTE_DIRECTORY != 0 {
        Tipo::Carpeta
    } else {
        Tipo::Archivo
    };
    let mut en_disco = u64::try_from(reservado).unwrap_or(0);
    let especial = atributos & (w::FILE_ATTRIBUTE_SPARSE_FILE | w::FILE_ATTRIBUTE_COMPRESSED) != 0;
    // Con un archivo en la nube no se pregunta nada más, para no despertarlo.
    if especial
        && tipo == Tipo::Archivo
        && atributos & EN_NUBE == 0
        && let Some(n) = ocupa(&carpeta.join(&nombre))
    {
        en_disco = n;
    }
    let enlaces = (tipo == Tipo::Archivo && en_disco >= GRANDE && atributos & EN_NUBE == 0)
        .then(|| numero_enlaces(&carpeta.join(&nombre)).ok())
        .flatten();
    Entrada {
        nombre,
        tipo,
        en_disco,
        id,
        logico: if tipo == Tipo::Carpeta {
            0
        } else {
            u64::try_from(logico).unwrap_or(0)
        },
        enlaces,
        modificado: fecha / 10_000_000 - EPOCA,
        nanos: u32::try_from(fecha % 10_000_000).unwrap_or(0) * 100,
        en_nube: atributos & EN_NUBE != 0,
    }
}

/// Bytes reales de un archivo disperso o comprimido.
fn ocupa(ruta: &Path) -> Option<u64> {
    let r = ancha(ruta);
    let mut alto = 0u32;
    // SAFETY: `r` termina en nulo y `alto` es un `u32` válido durante la llamada.
    let (bajo, error) = unsafe {
        SetLastError(0);
        (
            w::GetCompressedFileSizeW(r.as_ptr(), &raw mut alto),
            GetLastError(),
        )
    };
    (bajo != w::INVALID_FILE_SIZE || error == 0).then(|| u64::from(alto) << 32 | u64::from(bajo))
}

/// Búfer alineado a 8 bytes, como exige `FILE_ID_EXTD_DIR_INFO`.
const PALABRAS: usize = 8 * 1024;

pub(crate) fn leer_carpeta(
    ruta: &Path,
    recibir: &mut dyn FnMut(io::Result<Entrada>) -> bool,
) -> io::Result<()> {
    const FIJO: usize = std::mem::offset_of!(w::FILE_ID_EXTD_DIR_INFO, FileName);
    let dir = abrir(ruta, w::FILE_LIST_DIRECTORY)?;
    let volumen = identificar(&dir).map_or(u64::MAX, |i| i.volumen);
    let mut bufer = vec![0u64; PALABRAS];
    let bytes = PALABRAS * 8;
    let mut primera = true;
    loop {
        // SAFETY: `dir` sigue abierto y `bufer` tiene exactamente `bytes` bytes.
        let bien = unsafe {
            w::GetFileInformationByHandleEx(
                dir.as_raw_handle().cast(),
                w::FileIdExtdDirectoryInfo,
                bufer.as_mut_ptr().cast(),
                bytes as u32,
            )
        };
        if bien == 0 {
            let e = io::Error::last_os_error();
            if e.raw_os_error() == Some(ERROR_NO_MORE_FILES as i32) {
                return Ok(());
            }
            // FAT, exFAT y algunas unidades de red no conocen esta consulta.
            return if primera {
                leer_simple(ruta, recibir)
            } else {
                Err(e)
            };
        }
        primera = false;
        let base = bufer.as_ptr().cast::<u8>();
        let mut pos = 0usize;
        loop {
            if pos + size_of::<w::FILE_ID_EXTD_DIR_INFO>() > bytes {
                return Err(io::Error::other("respuesta de directorio incoherente"));
            }
            // SAFETY: `pos` está dentro del búfer (comprobado arriba) y el sistema
            // alinea cada registro a 8 bytes; `read_unaligned` no depende de ello.
            let d = unsafe {
                base.add(pos)
                    .cast::<w::FILE_ID_EXTD_DIR_INFO>()
                    .read_unaligned()
            };
            let largo = d.FileNameLength as usize / 2;
            if pos + FIJO + largo * 2 > bytes {
                return Err(io::Error::other("nombre fuera del búfer"));
            }
            let nombre: Vec<u16> = (0..largo)
                // SAFETY: los `largo` caracteres caben en el búfer (comprobado arriba).
                .map(|i| unsafe { base.add(pos + FIJO + i * 2).cast::<u16>().read_unaligned() })
                .collect();
            if nombre != [46] && nombre != [46, 46] {
                let id = Identidad {
                    volumen,
                    archivo: u128::from_le_bytes(d.FileId.Identifier),
                };
                let e = entrada(
                    Bruto {
                        nombre: OsString::from_wide(&nombre),
                        atributos: d.FileAttributes,
                        etiqueta: d.ReparsePointTag,
                        logico: d.EndOfFile,
                        reservado: d.AllocationSize,
                        fecha: d.LastWriteTime,
                        id,
                    },
                    ruta,
                );
                if !recibir(Ok(e)) {
                    return Ok(());
                }
            }
            if d.NextEntryOffset == 0 {
                break;
            }
            pos += d.NextEntryOffset as usize;
        }
    }
}

/// Volumen y archivo, preguntados a lo que ya está abierto. En FAT y exFAT el
/// número depende de dónde esté apuntado el archivo: cambia si se mueve.
fn identificar(f: &File) -> Option<Identidad> {
    let h = f.as_raw_handle().cast();
    let mut i = w::FILE_ID_INFO::default();
    // SAFETY: `f` sigue abierto y el tamaño indicado es el de `i`.
    let bien = unsafe {
        w::GetFileInformationByHandleEx(
            h,
            w::FileIdInfo,
            (&raw mut i).cast(),
            size_of::<w::FILE_ID_INFO>() as u32,
        )
    };
    if bien != 0 {
        return Some(Identidad {
            volumen: i.VolumeSerialNumber,
            archivo: u128::from_le_bytes(i.FileId.Identifier),
        });
    }
    let mut i = w::BY_HANDLE_FILE_INFORMATION::default();
    // SAFETY: `f` sigue abierto e `i` es una estructura válida para escribir.
    let bien = unsafe { w::GetFileInformationByHandle(h, &raw mut i) };
    let archivo = u128::from(i.nFileIndexHigh) << 32 | u128::from(i.nFileIndexLow);
    (bien != 0 && archivo != 0).then_some(Identidad {
        volumen: i.dwVolumeSerialNumber.into(),
        archivo,
    })
}

/// Bytes reservados para lo que ya está abierto.
fn reservado(f: &File) -> Option<u64> {
    let mut i = w::FILE_STANDARD_INFO::default();
    // SAFETY: `f` sigue abierto y el tamaño indicado es el de `i`.
    let bien = unsafe {
        w::GetFileInformationByHandleEx(
            f.as_raw_handle().cast(),
            w::FileStandardInfo,
            (&raw mut i).cast(),
            size_of::<w::FILE_STANDARD_INFO>() as u32,
        )
    };
    (bien != 0).then(|| u64::try_from(i.AllocationSize).unwrap_or(0))
}

/// Alternativa sin identidad de archivo ni tamaño reservado.
fn leer_simple(
    ruta: &Path,
    recibir: &mut dyn FnMut(io::Result<Entrada>) -> bool,
) -> io::Result<()> {
    for e in std::fs::read_dir(ruta)? {
        let r = e.and_then(|e| {
            let m = e.metadata()?;
            Ok(con(e.file_name(), &m, ruta, None))
        });
        if !recibir(r) {
            break;
        }
    }
    Ok(())
}

/// `abierto` da la identidad y el tamaño reservado; sin él, la entrada es anónima.
fn con(nombre: OsString, m: &std::fs::Metadata, carpeta: &Path, abierto: Option<&File>) -> Entrada {
    use std::os::windows::fs::MetadataExt;
    // `is_symlink` de la biblioteca estándar equivale al bit «name surrogate».
    let etiqueta = if m.is_symlink() { 0x2000_0000 } else { 0 };
    let n = i64::try_from(m.file_size()).unwrap_or(0);
    let fecha = i64::try_from(m.last_write_time()).unwrap_or(0);
    let b = Bruto {
        nombre,
        atributos: m.file_attributes(),
        etiqueta,
        logico: n,
        reservado: abierto
            .and_then(reservado)
            .and_then(|r| i64::try_from(r).ok())
            .unwrap_or(n),
        fecha,
        id: abierto
            .and_then(identificar)
            .unwrap_or(Identidad::DESCONOCIDA),
    };
    entrada(b, carpeta)
}

pub(crate) fn describir(ruta: &Path) -> io::Result<Entrada> {
    // Todo sale del mismo archivo abierto: nadie puede cambiarlo entre medias.
    let abierto = abrir(ruta, w::FILE_READ_ATTRIBUTES).ok();
    let m = match &abierto {
        Some(f) => f.metadata()?,
        // Algunos archivos del sistema no se dejan abrir, pero sí listar.
        None if entra(ruta) => ruta.metadata()?,
        None => ruta.symlink_metadata()?,
    };
    let mut e = con(
        ruta.file_name().unwrap_or_default().to_owned(),
        &m,
        ruta.parent().unwrap_or(ruta),
        abierto.as_ref(),
    );
    if e.tipo == Tipo::Carpeta {
        e.en_disco = 0;
    }
    Ok(e)
}

pub(crate) fn abrir_contenido(ruta: &Path) -> io::Result<File> {
    abrir(ruta, w::FILE_READ_DATA | w::FILE_READ_ATTRIBUTES)
}

pub(crate) fn espacio(ruta: &Path) -> io::Result<Espacio> {
    let r = ancha(ruta);
    let (mut disponible, mut total, mut libre) = (0u64, 0u64, 0u64);
    // SAFETY: `r` termina en nulo y los tres punteros son válidos.
    let bien = unsafe {
        w::GetDiskFreeSpaceExW(
            r.as_ptr(),
            &raw mut disponible,
            &raw mut total,
            &raw mut libre,
        )
    };
    if bien == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(Espacio {
        total,
        usado: total.saturating_sub(libre),
        disponible,
    })
}

/// Windows frena los programas que no están en primer plano. Con `true` se pide
/// velocidad normal para este; con `false`, vuelve a decidir el sistema.
pub(crate) fn sin_freno(si: bool) {
    use windows_sys::Win32::System::Threading as th;
    let estado = th::PROCESS_POWER_THROTTLING_STATE {
        Version: th::PROCESS_POWER_THROTTLING_CURRENT_VERSION,
        ControlMask: if si {
            th::PROCESS_POWER_THROTTLING_EXECUTION_SPEED
        } else {
            0
        },
        StateMask: 0,
    };
    // SAFETY: es el propio proceso, y el tamaño indicado es el de la estructura. Si
    // Windows no lo admite, falla sin efecto.
    unsafe {
        th::SetProcessInformation(
            th::GetCurrentProcess(),
            th::ProcessPowerThrottling,
            (&raw const estado).cast(),
            size_of_val(&estado) as u32,
        );
    }
}

/// Cuánto cabe aún en la papelera del disco de `ruta`, según el tope que tiene
/// puesto esta persona. `None` si Windows no lo dice.
#[must_use]
pub fn hueco_papelera(ruta: &Path) -> Option<u64> {
    use std::path::{Component, Prefix};
    use windows_sys::Win32::System::Registry as reg;
    use windows_sys::Win32::UI::Shell::{SHQUERYRBINFO, SHQueryRecycleBinW};
    let letra = match ruta.components().next()? {
        Component::Prefix(p) => match p.kind() {
            Prefix::Disk(l) | Prefix::VerbatimDisk(l) => char::from(l),
            _ => return None,
        },
        _ => return None,
    };
    let raiz = ancha(Path::new(&format!("{letra}:\\")));
    let mut nombre = [0u16; 64];
    // SAFETY: `raiz` termina en nulo y el tamaño indicado es el del búfer.
    let bien = unsafe {
        w::GetVolumeNameForVolumeMountPointW(
            raiz.as_ptr(),
            nombre.as_mut_ptr(),
            nombre.len() as u32,
        )
    };
    if bien == 0 {
        return None;
    }
    let nombre = String::from_utf16_lossy(&nombre);
    let guid = &nombre[nombre.find('{')?..=nombre.find('}')?];
    let clave = ancha(Path::new(&format!(
        r"Software\Microsoft\Windows\CurrentVersion\Explorer\BitBucket\Volume\{guid}"
    )));
    let leer = |valor: &str| {
        let valor = ancha(Path::new(valor));
        let (mut n, mut largo) = (0u32, 4u32);
        // SAFETY: las cadenas terminan en nulo y `n` tiene los 4 bytes que se anuncian.
        let r = unsafe {
            reg::RegGetValueW(
                reg::HKEY_CURRENT_USER,
                clave.as_ptr(),
                valor.as_ptr(),
                reg::RRF_RT_REG_DWORD,
                std::ptr::null_mut(),
                (&raw mut n).cast(),
                &raw mut largo,
            )
        };
        (r == 0).then_some(n)
    };
    if leer("NukeOnDelete") == Some(1) {
        return Some(0);
    }
    let tope = u64::from(leer("MaxCapacity")?) << 20;
    let mut dentro = SHQUERYRBINFO {
        cbSize: size_of::<SHQUERYRBINFO>() as u32,
        ..SHQUERYRBINFO::default()
    };
    // SAFETY: `raiz` termina en nulo y la estructura lleva su propio tamaño.
    let r = unsafe { SHQueryRecycleBinW(raiz.as_ptr(), &raw mut dentro) };
    let usado = if r == 0 { dentro.i64Size } else { 0 };
    Some(tope.saturating_sub(u64::try_from(usado).unwrap_or(0)))
}

pub(crate) fn volumen(ruta: &Path) -> io::Result<Volumen> {
    let r = ancha(ruta);
    let mut punto = [0u16; 1024];
    // SAFETY: `r` termina en nulo; el tamaño indicado es el del búfer.
    if unsafe { w::GetVolumePathNameW(r.as_ptr(), punto.as_mut_ptr(), punto.len() as u32) } == 0 {
        return Err(io::Error::last_os_error());
    }
    let mut tipo = [0u16; 64];
    // SAFETY: `punto` termina en nulo; los punteros nulos son opcionales.
    let bien = unsafe {
        w::GetVolumeInformationW(
            punto.as_ptr(),
            std::ptr::null_mut(),
            0,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            tipo.as_mut_ptr(),
            tipo.len() as u32,
        )
    };
    if bien == 0 {
        return Err(io::Error::last_os_error());
    }
    let texto = |b: &[u16]| {
        let n = b.iter().position(|c| *c == 0).unwrap_or(b.len());
        String::from_utf16_lossy(&b[..n])
    };
    let sin_barra = |s: &str| s.trim_end_matches('\\').to_lowercase();
    // Los montajes en carpetas son puntos de reanálisis y ya no se siguen.
    Ok(Volumen {
        sistema: texto(&tipo).to_lowercase(),
        es_raiz: sin_barra(&texto(&punto)) == sin_barra(&ruta.to_string_lossy()),
        montajes: Vec::new(),
    })
}

pub(crate) fn numero_enlaces(ruta: &Path) -> io::Result<u64> {
    let f = abrir(ruta, w::FILE_READ_ATTRIBUTES)?;
    let mut i = w::BY_HANDLE_FILE_INFORMATION::default();
    // SAFETY: `f` sigue abierto e `i` es una estructura válida para escribir.
    if unsafe { w::GetFileInformationByHandle(f.as_raw_handle().cast(), &raw mut i) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(i.nNumberOfLinks.into())
}

/// Windows admite UTF-16 mal formado, que Rust guarda como WTF-8. Se decodifica
/// a mano para no depender de una conversión sin comprobar.
pub(crate) fn nombre_desde_bytes(b: &[u8]) -> Cow<'_, OsStr> {
    if let Ok(s) = std::str::from_utf8(b) {
        return Cow::Borrowed(OsStr::new(s));
    }
    let mut ancho = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let sigue = |k: usize| u32::from(b.get(i + k).copied().unwrap_or(0) & 0x3F);
        let c = u32::from(b[i]);
        let (punto, n) = match b[i] {
            0..=0x7F => (c, 1),
            0x80..=0xDF => ((c & 0x1F) << 6 | sigue(1), 2),
            0xE0..=0xEF => ((c & 0x0F) << 12 | sigue(1) << 6 | sigue(2), 3),
            _ => (
                (c & 0x07) << 18 | sigue(1) << 12 | sigue(2) << 6 | sigue(3),
                4,
            ),
        };
        if let Ok(u) = u16::try_from(punto) {
            ancho.push(u);
        } else if let Some(ch) = char::from_u32(punto) {
            ancho.extend_from_slice(ch.encode_utf16(&mut [0; 2]));
        }
        i += n;
    }
    Cow::Owned(OsString::from_wide(&ancho))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Listar y describir dan la misma identidad, y cada archivo la suya.
    #[test]
    fn la_identidad_es_propia_y_coincide_al_listar() {
        let c = diskspace_pruebas::Caja::nueva().unwrap();
        let a = c.archivo("a", 1).unwrap();
        let b = c.archivo("b", 1).unwrap();
        c.enlace_duro("a", "c").unwrap();
        let id = |p: &Path| describir(p).unwrap().id;
        assert!(id(&a) != id(&b) && id(&a) != Identidad::DESCONOCIDA);
        assert_eq!(id(&a), id(&c.ruta().join("c")));
        leer_carpeta(c.ruta(), &mut |e| {
            let e = e.unwrap();
            assert_eq!(e.id, id(&c.ruta().join(&e.nombre)));
            true
        })
        .unwrap();
    }

    #[test]
    fn conserva_nombres_con_utf16_mal_formado() {
        for n in [
            &[0x61, 0xD800, 0x62][..],
            &[0xDC00],
            &[0xD83D, 0xDE00, 0xD83D],
            &[0xE9, 0x4E2D],
        ] {
            let o = OsString::from_wide(n);
            assert_eq!(&*nombre_desde_bytes(o.as_encoded_bytes()), o.as_os_str());
        }
    }
}
