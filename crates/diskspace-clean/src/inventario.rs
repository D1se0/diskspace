use crate::fallo::{Fallo, R};
use diskspace_classify::Contexto;
use diskspace_classify::proteccion::protegida;
use diskspace_core::{MotivoLimpieza as M, ruta_visible};
use diskspace_platform::{Entrada, Identidad, Tipo, describir, leer_carpeta};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Más allá de esto no se pregunta archivo a archivo quién los usa.
const RUTAS: usize = 4001;

/// Lo que distingue a un archivo de otro: si algo cambia, ya no es el mismo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct Clave {
    pub id: Identidad,
    tipo: u8,
    logico: u64,
    modificado: i64,
    nanos: u32,
}

impl Clave {
    pub(crate) fn de(e: &Entrada) -> Self {
        Self::nueva(e.id, e.tipo, e.logico, e.modificado, e.nanos)
    }

    pub(crate) fn nueva(
        id: Identidad,
        tipo: Tipo,
        logico: u64,
        modificado: i64,
        nanos: u32,
    ) -> Self {
        // La fecha de una carpeta cambia sola; su contenido ya se compara aparte.
        let si = tipo != Tipo::Carpeta;
        Self {
            id,
            tipo: match tipo {
                Tipo::Archivo => 0,
                Tipo::Carpeta => 1,
                Tipo::Enlace => 2,
                Tipo::Otro => 3,
            },
            logico: if si { logico } else { 0 },
            modificado: if si { modificado } else { 0 },
            nanos: if si { nanos } else { 0 },
        }
    }
}

/// Todo lo que hay en un elemento, leído ahora mismo.
#[derive(Debug, Clone)]
pub(crate) struct Inventario {
    pub id: Identidad,
    pub huella: [u8; 32],
    pub archivos: u64,
    pub en_disco: u64,
    pub recuperable: u64,
    pub nube: bool,
    /// La modificación más reciente: segundos y nanosegundos.
    pub ultima: (i64, u32),
    /// Archivos, hasta [`RUTAS`].
    pub rutas: Vec<PathBuf>,
    /// Cada cosa vista. Solo esto se puede borrar para siempre.
    pub vistos: HashSet<Clave>,
}

/// Recorre `ruta` sin seguir enlaces ni salir del disco. Falla si contiene
/// algo protegido, ilegible o de otro volumen: entonces no se toca nada.
///
/// `contexto` es `None` al mirar algo que ya está en la papelera.
pub(crate) fn tomar(ruta: &Path, contexto: Option<&Contexto>) -> R<Inventario> {
    let raiz = describir(ruta)?;
    match raiz.tipo {
        Tipo::Enlace => return Err(M::Enlace.into()),
        Tipo::Otro => return Err(Fallo::con(M::Otro, "no es un archivo ni una carpeta")),
        Tipo::Archivo | Tipo::Carpeta => {}
    }
    if raiz.id == Identidad::DESCONOCIDA {
        return Err(anonimo(ruta));
    }
    let mut v = Cuenta::nueva(raiz.id);
    v.anotar(&raiz, ruta, false);
    let mut pendientes = Vec::new();
    if raiz.tipo == Tipo::Carpeta {
        let partes = contexto.map_or_else(Vec::new, |c| c.so.partes(&ruta.to_string_lossy()));
        pendientes.push((ruta.to_owned(), partes));
    }
    while let Some((carpeta, partes)) = pendientes.pop() {
        let ilegible = |e: std::io::Error| match e.kind() {
            std::io::ErrorKind::NotFound => Fallo::con(M::Cambiado, e),
            _ => Fallo::con(M::Ilegible, format!("{}: {e}", ruta_visible(&carpeta))),
        };
        let mut lista = Vec::new();
        let mut error = None;
        leer_carpeta(&carpeta, &mut |e| match e {
            Ok(e) => {
                lista.push(e);
                true
            }
            Err(e) => {
                error = Some(e);
                false
            }
        })
        .map_err(ilegible)?;
        if let Some(e) = error {
            return Err(ilegible(e));
        }
        // El sistema no garantiza ningún orden.
        lista.sort_by(|a, b| a.nombre.cmp(&b.nombre));
        v.carpeta(lista.len());
        for mut e in lista {
            let r = carpeta.join(&e.nombre);
            // FAT y exFAT no la dan al listar: se pregunta uno a uno.
            if e.id.volumen == Identidad::DESCONOCIDA.volumen {
                e = describir(&r).map_err(ilegible)?;
                if e.id == Identidad::DESCONOCIDA {
                    return Err(anonimo(&r));
                }
            }
            if e.id.volumen != raiz.id.volumen {
                return Err(Fallo::con(M::OtroVolumen, ruta_visible(&r)));
            }
            let mut p = Vec::new();
            if let Some(c) = contexto {
                p.clone_from(&partes);
                p.push(c.so.nombre(&e.nombre.to_string_lossy()));
                if protegida(&p, c).is_some() {
                    return Err(Fallo::con(M::Protegido, ruta_visible(&r)));
                }
            }
            v.anotar(&e, &r, true);
            if e.tipo == Tipo::Carpeta {
                pendientes.push((r, p));
            }
        }
    }
    Ok(v.cerrar())
}

/// Sin identidad no se puede comprobar después que siga siendo el mismo.
fn anonimo(p: &Path) -> Fallo {
    Fallo::con(
        M::Ilegible,
        format!("{}: el sistema no lo identifica", ruta_visible(p)),
    )
}

/// Como [`tomar`], pero para recordarlo y compararlo después.
///
/// El sistema sella las fechas a saltos: dos escrituras muy seguidas pueden
/// llevar la misma. Si algo acaba de cambiar, se espera a que el reloj avance
/// y se vuelve a leer; así, todo cambio posterior tendrá otra fecha.
pub(crate) fn tomar_estable(ruta: &Path, contexto: &Contexto) -> R<Inventario> {
    for _ in 0..4 {
        // Cuenta desde antes de leer, por si la lectura es larga.
        let ahora = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| i128::try_from(d.as_millis()).unwrap_or(0));
        let inv = tomar(ruta, Some(contexto))?;
        let (s, n) = inv.ultima;
        // FAT solo guarda las fechas de dos en dos segundos.
        let salto = if n % 10_000_000 == 0 { 2100u32 } else { 50 };
        let ultima = i128::from(s) * 1000 + i128::from(n / 1_000_000);
        let hace = ahora - ultima;
        // Una fecha del futuro no la va a repetir ningún cambio normal.
        if hace.abs() > salto.into() {
            return Ok(inv);
        }
        std::thread::sleep(Duration::from_millis(salto.into()));
    }
    Err(Fallo::con(M::EnUso, "algo lo está cambiando ahora mismo"))
}

struct Cuenta {
    v: Inventario,
    h: blake3::Hasher,
    /// Nombres vistos, nombres totales y tamaño de cada enlace duro.
    duros: HashMap<Identidad, (u64, u64, u64)>,
}

impl Cuenta {
    fn nueva(id: Identidad) -> Self {
        Self {
            v: Inventario {
                id,
                huella: [0; 32],
                archivos: 0,
                en_disco: 0,
                recuperable: 0,
                nube: false,
                ultima: (0, 0),
                rutas: Vec::new(),
                vistos: HashSet::new(),
            },
            h: blake3::Hasher::new(),
            duros: HashMap::new(),
        }
    }

    /// Marca dónde empieza el contenido de una carpeta.
    fn carpeta(&mut self, cuantos: usize) {
        self.h.update(&(cuantos as u64).to_le_bytes());
    }

    /// El nombre de la raíz no cuenta: cambia al ir a la papelera.
    fn anotar(&mut self, e: &Entrada, donde: &Path, con_nombre: bool) {
        let c = Clave::de(e);
        let h = &mut self.h;
        if con_nombre {
            let n = e.nombre.as_encoded_bytes();
            h.update(&(n.len() as u64).to_le_bytes());
            h.update(n);
        }
        h.update(&c.id.archivo.to_le_bytes());
        h.update(&[c.tipo]);
        h.update(&c.logico.to_le_bytes());
        h.update(&c.modificado.to_le_bytes());
        h.update(&c.nanos.to_le_bytes());
        let v = &mut self.v;
        v.vistos.insert(c);
        v.nube |= e.en_nube;
        if e.tipo == Tipo::Carpeta {
            v.en_disco += e.en_disco;
            v.recuperable += e.en_disco;
            return;
        }
        v.ultima = v.ultima.max((e.modificado, e.nanos));
        v.archivos += 1;
        if v.rutas.len() < RUTAS {
            v.rutas.push(donde.to_owned());
        }
        let Some(n) = e.enlaces.filter(|n| *n > 1) else {
            v.en_disco += e.en_disco;
            v.recuperable += e.en_disco;
            return;
        };
        let d = self.duros.entry(e.id).or_insert((0, n, e.en_disco));
        d.0 += 1;
        if d.0 == 1 {
            v.en_disco += e.en_disco;
        }
        // Solo se libera si se van todos sus nombres.
        if d.0 == d.1 {
            v.recuperable += d.2;
        }
    }

    fn cerrar(mut self) -> Inventario {
        self.v.huella = *self.h.finalize().as_bytes();
        self.v
    }
}
