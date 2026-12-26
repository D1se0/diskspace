//! Registro de operaciones en SQLite.
//!
//! Cada cambio se escribe en el disco **antes** de la acción que describe
//! (`synchronous = FULL`), para poder saber después qué pasó. Esta crate no
//! toca los archivos del usuario: si su base está dañada, la deja donde está
//! y abre otra al lado.

mod notas;

pub use notas::{Notas, Retrato, Silenciado};

use diskspace_core::{
    ElementoHistorial, ElementoPlan, EstadoElemento, ModoLimpieza, MotivoLimpieza, Operacion,
};
use diskspace_platform::{Identidad, nombre_desde_bytes};
use rusqlite::{Connection, OptionalExtension, Row, params};
use serde::Serialize;
use serde::de::DeserializeOwned;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Fallo del registro. Sin registro no se retira nada.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// De SQLite, incluido «disco lleno».
    #[error("no puedo escribir el historial: {0}")]
    Base(#[from] rusqlite::Error),
    /// Al crear la carpeta de datos.
    #[error("no puedo crear la carpeta de datos: {0}")]
    Carpeta(#[from] std::io::Error),
    /// Un valor guardado no se entiende.
    #[error("el historial tiene un dato ilegible: {0}")]
    Dato(#[from] serde_json::Error),
    /// Lo creó una versión más nueva.
    #[error("este historial es de una versión más nueva de Diskspace")]
    MasNuevo,
    /// No hay un número más alto disponible.
    #[error("el historial está lleno")]
    Lleno,
}

/// Una migración por versión. Nunca se cambian las publicadas: se añaden.
const MIGRACIONES: &[&str] = &[
    "
CREATE TABLE operacion (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  fecha INTEGER NOT NULL,
  estado TEXT NOT NULL DEFAULT 'plan',
  modo TEXT,
  instantaneas INTEGER NOT NULL,
  volumen BLOB,
  libre_antes INTEGER,
  libre_despues INTEGER,
  cancelada INTEGER NOT NULL DEFAULT 0,
  interrumpida INTEGER NOT NULL DEFAULT 0
);
CREATE TABLE elemento (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  operacion INTEGER NOT NULL REFERENCES operacion(id) ON DELETE CASCADE,
  datos TEXT NOT NULL,
  ruta BLOB NOT NULL,
  id_volumen TEXT NOT NULL,
  id_archivo TEXT NOT NULL,
  huella BLOB NOT NULL,
  estado TEXT NOT NULL,
  motivo TEXT,
  detalle TEXT,
  lugar BLOB,
  info BLOB,
  destino BLOB
);
CREATE INDEX elemento_operacion ON elemento(operacion);
CREATE INDEX elemento_estado ON elemento(estado);
",
    "
CREATE TABLE testigo (
  elemento INTEGER NOT NULL REFERENCES elemento(id) ON DELETE CASCADE,
  ruta BLOB NOT NULL
);
CREATE INDEX testigo_elemento ON testigo(elemento);
CREATE TABLE foto (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  raiz BLOB NOT NULL,
  fecha INTEGER NOT NULL,
  en_disco INTEGER NOT NULL,
  minimo INTEGER NOT NULL
);
CREATE INDEX foto_raiz ON foto(raiz, fecha);
CREATE TABLE foto_nodo (
  foto INTEGER NOT NULL REFERENCES foto(id) ON DELETE CASCADE,
  n INTEGER NOT NULL,
  padre INTEGER NOT NULL,
  nombre BLOB NOT NULL,
  en_disco INTEGER NOT NULL,
  PRIMARY KEY (foto, n)
) WITHOUT ROWID;
CREATE TABLE ignorado (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  ruta BLOB NOT NULL UNIQUE,
  fecha INTEGER NOT NULL
);
",
];

/// Un elemento con lo necesario para actuar. Las rutas conservan sus bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Elemento {
    /// Número en el registro. Antes de guardarlo, 0.
    pub id: u32,
    /// Lo que se enseñó al revisarlo.
    pub datos: ElementoPlan,
    /// Dónde estaba.
    pub ruta: PathBuf,
    /// Qué archivo o carpeta era.
    pub identidad: Identidad,
    /// Resumen de todo su contenido.
    pub huella: [u8; 32],
    /// Punto en el que está.
    pub estado: EstadoElemento,
    /// Por qué no se hizo.
    pub motivo: Option<MotivoLimpieza>,
    /// Detalle técnico.
    pub detalle: Option<String>,
    /// Dónde quedó en la papelera.
    pub lugar: Option<PathBuf>,
    /// Archivo de la papelera que lo describe.
    pub info: Option<PathBuf>,
    /// A dónde se restaura, si no es a su sitio.
    pub destino: Option<PathBuf>,
    /// Si se retira por ser una copia, las que se conservan. Vacío si no.
    pub testigos: Vec<PathBuf>,
}

/// Una operación tal como está guardada.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Guardada {
    /// Número.
    pub id: u32,
    /// Milisegundos desde 1970.
    pub fecha: i64,
    /// `None` si solo es un plan.
    pub modo: Option<ModoLimpieza>,
    /// Ya terminó o se reconcilió.
    pub terminada: bool,
    /// Se detuvo a petición.
    pub cancelada: bool,
    /// Se cerró la app a mitad.
    pub interrumpida: bool,
    /// Espacio libre antes y después.
    pub medido: Option<i64>,
    /// Puede haber instantáneas.
    pub instantaneas: bool,
    /// Elementos en orden.
    pub elementos: Vec<Elemento>,
}

impl Guardada {
    /// Como la ve la interfaz. `restaurable` lo decide quien mira el disco.
    #[must_use]
    pub fn vista(&self, sigue: &dyn Fn(&Elemento) -> bool) -> Operacion {
        let elementos: Vec<ElementoHistorial> = self
            .elementos
            .iter()
            .map(|e| {
                let restaurable = e.estado == EstadoElemento::EnPapelera && sigue(e);
                // Otro programa ha vaciado la papelera, o su disco no está.
                let falta = e.estado == EstadoElemento::EnPapelera && !restaurable;
                // A medio camino en un disco que no está: se aclara cuando vuelva.
                let espera = e.motivo == Some(MotivoLimpieza::SinDisco)
                    && e.estado != EstadoElemento::Omitido;
                ElementoHistorial {
                    id: e.id,
                    nombre: e.datos.nombre.clone(),
                    ruta: e.datos.ruta.clone(),
                    categoria: e.datos.categoria,
                    veredicto: e.datos.veredicto,
                    evidencias: e.datos.evidencias.clone(),
                    en_disco: e.datos.en_disco,
                    recuperable: e.datos.recuperable,
                    archivos: e.datos.archivos,
                    estado: if falta || espera {
                        EstadoElemento::Perdido
                    } else {
                        e.estado
                    },
                    motivo: if falta {
                        Some(MotivoLimpieza::SinRastro)
                    } else {
                        // Lo que faltaba y ha vuelto ya no tiene nada que explicar.
                        e.motivo
                            .filter(|m| !(restaurable && *m == MotivoLimpieza::SinRastro))
                    },
                    detalle: e.detalle.clone(),
                    restaurable,
                }
            })
            .collect();
        let suma = |x: EstadoElemento| {
            elementos
                .iter()
                .filter(|e| e.estado == x)
                .map(|e| e.recuperable)
                .sum()
        };
        Operacion {
            id: self.id,
            fecha: self.fecha,
            modo: self.modo.unwrap_or(ModoLimpieza::Papelera),
            cancelada: self.cancelada,
            interrumpida: self.interrumpida,
            en_papelera: suma(EstadoElemento::EnPapelera),
            borrado: suma(EstadoElemento::Borrado),
            medido: self.medido,
            elementos,
        }
    }
}

/// El registro abierto.
#[derive(Debug)]
pub struct Registro {
    con: Connection,
    ruta: PathBuf,
}

fn texto<T: Serialize>(v: &T) -> Result<String, Error> {
    Ok(serde_json::to_string(v)?)
}

fn leer<T: DeserializeOwned>(s: &str) -> Result<T, Error> {
    Ok(serde_json::from_str(s)?)
}

fn bytes(p: &Path) -> &[u8] {
    p.as_os_str().as_encoded_bytes()
}

fn ruta(b: Option<Vec<u8>>) -> Option<PathBuf> {
    b.map(|b| PathBuf::from(nombre_desde_bytes(&b).into_owned()))
}

fn con_signo(n: u64) -> i64 {
    i64::try_from(n).unwrap_or(i64::MAX)
}

impl Registro {
    /// Lo que se recuerda aparte de las operaciones.
    pub fn notas(&mut self) -> Notas<'_> {
        Notas { con: &mut self.con }
    }

    /// Abre o crea el registro. Si el que hay está dañado, no se toca: se usa
    /// otro nuevo y se devuelve la ruta del dañado.
    ///
    /// # Errors
    /// Si no se puede escribir, o si es de una versión más nueva.
    pub fn abrir(carpeta: &Path) -> Result<(Self, Option<PathBuf>), Error> {
        crear_privada(carpeta)?;
        let mut danado = None;
        for n in 1..100 {
            let r = carpeta.join(if n == 1 {
                "historial.db".into()
            } else {
                format!("historial-{n}.db")
            });
            match Self::probar(&r) {
                Err(Error::Base(e)) if es_dano(&e) => danado = Some(r),
                // Solo se avisa la primera vez, al crear el sustituto.
                otro => {
                    let (reg, nuevo) = otro?;
                    return Ok((reg, danado.filter(|_| nuevo)));
                }
            }
        }
        Err(Error::Lleno)
    }

    fn probar(r: &Path) -> Result<(Self, bool), Error> {
        let mut con = Connection::open(r)?;
        con.busy_timeout(Duration::from_secs(5))?;
        // Cada paso llega al disco antes de seguir.
        con.pragma_update_and_check(None, "journal_mode", "WAL", |_| Ok(()))?;
        con.pragma_update(None, "synchronous", "FULL")?;
        con.pragma_update(None, "foreign_keys", true)?;
        let sano: String = con.query_row("PRAGMA quick_check(1)", [], |f| f.get(0))?;
        if sano != "ok" {
            return Err(rusqlite::Error::SqliteFailure(
                rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_CORRUPT),
                Some(sano),
            )
            .into());
        }
        let t = con.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let version: usize =
            t.query_row("PRAGMA user_version", [], |f| f.get::<_, u32>(0))? as usize;
        if version > MIGRACIONES.len() {
            return Err(Error::MasNuevo);
        }
        for m in &MIGRACIONES[version..] {
            t.execute_batch(m)?;
        }
        t.pragma_update(None, "user_version", MIGRACIONES.len() as u32)?;
        t.commit()?;
        Ok((
            Self {
                con,
                ruta: r.to_owned(),
            },
            version == 0,
        ))
    }

    /// Archivo que se está usando.
    #[must_use]
    pub fn ruta(&self) -> &Path {
        &self.ruta
    }

    /// Guarda un plan y devuelve su número y los de sus elementos.
    ///
    /// # Errors
    /// Los de escritura.
    pub fn guardar_plan(
        &mut self,
        fecha: i64,
        instantaneas: bool,
        elementos: &mut [Elemento],
    ) -> Result<u32, Error> {
        let t = self.con.transaction()?;
        // Un plan de hace más de un día ya no describe el disco.
        t.execute(
            "DELETE FROM operacion WHERE estado = 'plan' AND fecha < ?1",
            [fecha - 86_400_000],
        )?;
        t.execute(
            "INSERT INTO operacion (fecha, instantaneas) VALUES (?1, ?2)",
            params![fecha, instantaneas],
        )?;
        let id = u32::try_from(t.last_insert_rowid()).map_err(|_| Error::Lleno)?;
        for e in elementos.iter_mut() {
            t.prepare_cached(
                "INSERT INTO elemento (operacion, datos, ruta, id_volumen, id_archivo, huella, estado, motivo, detalle)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            )?
            .execute(params![
                id,
                texto(&e.datos)?,
                bytes(&e.ruta),
                e.identidad.volumen.to_string(),
                e.identidad.archivo.to_string(),
                e.huella,
                texto(&e.estado)?,
                e.motivo.as_ref().map(texto).transpose()?,
                e.detalle,
            ])?;
            e.id = u32::try_from(t.last_insert_rowid()).map_err(|_| Error::Lleno)?;
            e.datos.id = e.id;
            for x in &e.testigos {
                t.prepare_cached("INSERT INTO testigo (elemento, ruta) VALUES (?1, ?2)")?
                    .execute(params![e.id, bytes(x)])?;
            }
        }
        t.commit()?;
        Ok(id)
    }

    /// Convierte un plan en operación en marcha. Lo no elegido se descarta.
    /// Devuelve `false` si ese plan no existe o ya se usó.
    ///
    /// # Errors
    /// Los de escritura.
    pub fn empezar(
        &mut self,
        id: u32,
        modo: ModoLimpieza,
        elegidos: &[u32],
        fecha: i64,
        libre: Option<u64>,
    ) -> Result<bool, Error> {
        let t = self.con.transaction()?;
        let n = t.execute(
            "UPDATE operacion SET estado = 'en-marcha', modo = ?2, fecha = ?3, libre_antes = ?4
             WHERE id = ?1 AND estado = 'plan'",
            params![id, texto(&modo)?, fecha, libre.map(con_signo)],
        )?;
        let suyos: Vec<u32> = t
            .prepare("SELECT id FROM elemento WHERE operacion = ?1")?
            .query_map([id], |f| f.get(0))?
            .collect::<Result<_, _>>()?;
        for e in suyos.iter().filter(|e| !elegidos.contains(e)) {
            t.execute("DELETE FROM elemento WHERE id = ?1", [e])?;
        }
        t.commit()?;
        Ok(n == 1)
    }

    /// Anota en qué punto está un elemento. Al volver, ya está en el disco.
    ///
    /// # Errors
    /// Los de escritura.
    pub fn anotar(&self, e: &Elemento) -> Result<(), Error> {
        self.con
            .prepare_cached(
                "UPDATE elemento SET estado = ?2, motivo = ?3, detalle = ?4, lugar = ?5, info = ?6,
                 destino = ?7, id_volumen = ?8, id_archivo = ?9 WHERE id = ?1",
            )?
            .execute(params![
                e.id,
                texto(&e.estado)?,
                e.motivo.as_ref().map(texto).transpose()?,
                e.detalle,
                e.lugar.as_deref().map(bytes),
                e.info.as_deref().map(bytes),
                e.destino.as_deref().map(bytes),
                e.identidad.volumen.to_string(),
                e.identidad.archivo.to_string(),
            ])?;
        Ok(())
    }

    /// Cierra una operación.
    ///
    /// # Errors
    /// Los de escritura.
    pub fn terminar(&self, id: u32, libre: Option<u64>, cancelada: bool) -> Result<(), Error> {
        self.con.execute(
            "UPDATE operacion SET estado = 'terminada', libre_despues = ?2, cancelada = ?3 WHERE id = ?1",
            params![id, libre.map(con_signo), cancelada],
        )?;
        Ok(())
    }

    /// Guarda el espacio libre antes y después de vaciar.
    ///
    /// # Errors
    /// Los de escritura.
    pub fn medir(&self, id: u32, antes: u64, despues: u64) -> Result<(), Error> {
        self.con.execute(
            "UPDATE operacion SET libre_antes = ?2, libre_despues = ?3 WHERE id = ?1",
            params![id, con_signo(antes), con_signo(despues)],
        )?;
        Ok(())
    }

    /// Cierra una operación que quedó a mitad, ya comprobada en el disco.
    ///
    /// # Errors
    /// Los de escritura.
    pub fn cerrar_interrumpida(&self, id: u32) -> Result<(), Error> {
        self.con.execute(
            "UPDATE operacion SET estado = 'terminada', interrumpida = 1 WHERE id = ?1",
            [id],
        )?;
        Ok(())
    }

    /// Una operación o un plan.
    ///
    /// # Errors
    /// Los de lectura.
    pub fn operacion(&self, id: u32) -> Result<Option<Guardada>, Error> {
        let fila = self
            .con
            .query_row(
                "SELECT fecha, modo, estado, cancelada, interrumpida, libre_despues - libre_antes, instantaneas
                 FROM operacion WHERE id = ?1",
                [id],
                |f| {
                    Ok((
                        f.get::<_, Option<String>>(1)?,
                        Guardada {
                            id,
                            fecha: f.get(0)?,
                            modo: None,
                            terminada: f.get::<_, String>(2)? == "terminada",
                            cancelada: f.get(3)?,
                            interrumpida: f.get(4)?,
                            medido: f.get(5)?,
                            instantaneas: f.get(6)?,
                            elementos: Vec::new(),
                        },
                    ))
                },
            )
            .optional()?;
        let Some((modo, mut g)) = fila else {
            return Ok(None);
        };
        g.modo = modo.as_deref().map(leer).transpose()?;
        g.elementos = self.varios("operacion = ?1", id)?;
        Ok(Some(g))
    }

    fn varios(&self, filtro: &str, valor: u32) -> Result<Vec<Elemento>, Error> {
        let mut v: Vec<Elemento> = self
            .con
            .prepare_cached(&format!(
                "SELECT id, datos, ruta, id_volumen, id_archivo, huella, estado, motivo, detalle, lugar, info, destino
                 FROM elemento WHERE {filtro} ORDER BY id"
            ))?
            .query_map([valor], |f| Ok(elemento(f)))?
            .map(|r| r?)
            .collect::<Result<_, Error>>()?;
        let mut p = self
            .con
            .prepare_cached("SELECT ruta FROM testigo WHERE elemento = ?1 ORDER BY rowid")?;
        for e in &mut v {
            e.testigos = p
                .query_map([e.id], |f| Ok(ruta(f.get(0)?).unwrap_or_default()))?
                .collect::<Result<_, _>>()?;
        }
        Ok(v)
    }

    /// Un elemento con el número de su operación.
    ///
    /// # Errors
    /// Los de lectura.
    pub fn elemento(&self, id: u32) -> Result<Option<(u32, Elemento)>, Error> {
        let op = self
            .con
            .query_row("SELECT operacion FROM elemento WHERE id = ?1", [id], |f| {
                f.get(0)
            })
            .optional()?;
        let Some(op) = op else { return Ok(None) };
        Ok(self.varios("id = ?1", id)?.pop().map(|e| (op, e)))
    }

    /// Las operaciones hechas, de la más reciente a la más antigua.
    ///
    /// # Errors
    /// Los de lectura.
    pub fn historial(&self, cuantas: u32) -> Result<Vec<Guardada>, Error> {
        self.por_estado("estado <> 'plan'", cuantas)
    }

    /// Lo que quedó a mitad: operaciones sin cerrar y elementos a medio camino.
    ///
    /// # Errors
    /// Los de lectura.
    pub fn a_mitad(&self) -> Result<Vec<Guardada>, Error> {
        self.por_estado(
            r#"estado = 'en-marcha' OR (estado = 'terminada' AND id IN (SELECT operacion FROM elemento
               WHERE estado IN ('"moviendo"', '"restaurando"', '"borrando"')))"#,
            u32::MAX,
        )
    }

    fn por_estado(&self, filtro: &str, cuantas: u32) -> Result<Vec<Guardada>, Error> {
        let ids: Vec<u32> = self
            .con
            .prepare(&format!(
                "SELECT id FROM operacion WHERE {filtro} ORDER BY fecha DESC, id DESC LIMIT ?1"
            ))?
            .query_map([cuantas], |f| f.get(0))?
            .collect::<Result<_, _>>()?;
        ids.into_iter()
            .filter_map(|i| self.operacion(i).transpose())
            .collect()
    }
}

fn elemento(f: &Row<'_>) -> Result<Elemento, Error> {
    let numero = |i: usize| -> Result<String, rusqlite::Error> { f.get(i) };
    let (volumen, archivo) = (numero(3)?, numero(4)?);
    Ok(Elemento {
        id: f.get(0)?,
        datos: ElementoPlan {
            id: f.get(0)?,
            ..leer(&f.get::<_, String>(1)?)?
        },
        ruta: ruta(Some(f.get(2)?)).unwrap_or_default(),
        // Un número ilegible no coincide con ningún archivo: no se tocaría nada.
        identidad: Identidad {
            volumen: volumen.parse().unwrap_or(u64::MAX),
            archivo: archivo.parse().unwrap_or(u128::MAX),
        },
        huella: f.get(5)?,
        estado: leer(&f.get::<_, String>(6)?)?,
        motivo: f
            .get::<_, Option<String>>(7)?
            .as_deref()
            .map(leer)
            .transpose()?,
        detalle: f.get(8)?,
        lugar: ruta(f.get(9)?),
        info: ruta(f.get(10)?),
        destino: ruta(f.get(11)?),
        testigos: Vec::new(),
    })
}

fn es_dano(e: &rusqlite::Error) -> bool {
    matches!(
        e.sqlite_error_code(),
        Some(rusqlite::ErrorCode::DatabaseCorrupt | rusqlite::ErrorCode::NotADatabase)
    )
}

/// El historial cuenta qué había en el disco: solo lo puede leer su dueño.
fn crear_privada(p: &Path) -> std::io::Result<()> {
    let mut b = std::fs::DirBuilder::new();
    b.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut b, 0o700);
    b.create(p)
}

#[cfg(test)]
mod tests;
