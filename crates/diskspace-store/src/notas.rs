//! Análisis anteriores, para compararlos, y lo que no hay que sugerir.

use crate::{Error, bytes, con_signo, ruta};
use diskspace_core::Foto;
use rusqlite::{Connection, OptionalExtension, params};
use std::ffi::OsString;
use std::path::{Path, PathBuf};

const DIA: i64 = 86_400_000;
/// Se conservan siempre los últimos…
const RECIENTES: usize = 4;
/// …y, de los anteriores, uno al día hasta este total.
const MAXIMO: usize = 30;

/// Lo mayor de un análisis. Un hijo va siempre después de su padre.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Retrato {
    /// Todo lo que ocupa esto o más está en `nodos`.
    pub minimo: u64,
    /// Posición del padre, nombre y tamaño. El primero es la raíz.
    pub nodos: Vec<(u32, OsString, u64)>,
}

/// Algo que no se vuelve a sugerir.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Silenciado {
    /// Número.
    pub id: u32,
    /// Archivo o carpeta.
    pub ruta: PathBuf,
    /// Milisegundos desde 1970.
    pub fecha: i64,
}

/// Notas sobre el disco. No forman parte del historial.
#[derive(Debug)]
pub struct Notas<'a> {
    pub(crate) con: &'a mut Connection,
}

impl Notas<'_> {
    /// Guarda un análisis y olvida los que sobran de la misma raíz.
    ///
    /// # Errors
    /// Los de escritura.
    pub fn guardar_foto(&mut self, raiz: &Path, fecha: i64, r: &Retrato) -> Result<u32, Error> {
        let t = self.con.transaction()?;
        let en_disco = r.nodos.first().map_or(0, |n| n.2);
        t.execute(
            "INSERT INTO foto (raiz, fecha, en_disco, minimo) VALUES (?1, ?2, ?3, ?4)",
            params![bytes(raiz), fecha, con_signo(en_disco), con_signo(r.minimo)],
        )?;
        let id = u32::try_from(t.last_insert_rowid()).map_err(|_| Error::Lleno)?;
        {
            let mut p = t.prepare(
                "INSERT INTO foto_nodo (foto, n, padre, nombre, en_disco) VALUES (?1, ?2, ?3, ?4, ?5)",
            )?;
            for (n, (padre, nombre, tam)) in (0u32..).zip(&r.nodos) {
                p.execute(params![
                    id,
                    n,
                    padre,
                    nombre.as_encoded_bytes(),
                    con_signo(*tam)
                ])?;
            }
        }
        let todas: Vec<(u32, i64)> = t
            .prepare("SELECT id, fecha FROM foto WHERE raiz = ?1 ORDER BY fecha DESC, id DESC")?
            .query_map([bytes(raiz)], |f| Ok((f.get(0)?, f.get(1)?)))?
            .collect::<Result<_, _>>()?;
        for x in sobran(&todas) {
            t.execute("DELETE FROM foto WHERE id = ?1", [x])?;
        }
        t.commit()?;
        Ok(id)
    }

    /// Los análisis guardados de una raíz, del más reciente al más antiguo.
    ///
    /// # Errors
    /// Los de lectura.
    pub fn fotos(&self, raiz: &Path) -> Result<Vec<Foto>, Error> {
        Ok(self
            .con
            .prepare_cached(
                "SELECT id, fecha, en_disco FROM foto WHERE raiz = ?1 ORDER BY fecha DESC, id DESC",
            )?
            .query_map([bytes(raiz)], |f| {
                Ok(Foto {
                    id: f.get(0)?,
                    fecha: f.get(1)?,
                    en_disco: u64::try_from(f.get::<_, i64>(2)?).unwrap_or(0),
                })
            })?
            .collect::<Result<_, _>>()?)
    }

    /// Un análisis guardado de esa raíz.
    ///
    /// # Errors
    /// Los de lectura.
    pub fn foto(&self, raiz: &Path, id: u32) -> Result<Option<Retrato>, Error> {
        let minimo: Option<i64> = self
            .con
            .query_row(
                "SELECT minimo FROM foto WHERE id = ?1 AND raiz = ?2",
                params![id, bytes(raiz)],
                |f| f.get(0),
            )
            .optional()?;
        let Some(minimo) = minimo else {
            return Ok(None);
        };
        let nodos: Vec<(u32, OsString, u64)> = self
            .con
            .prepare_cached(
                "SELECT padre, nombre, en_disco FROM foto_nodo WHERE foto = ?1 ORDER BY n",
            )?
            .query_map([id], |f| {
                Ok((
                    f.get(0)?,
                    ruta(f.get(1)?).unwrap_or_default().into_os_string(),
                    u64::try_from(f.get::<_, i64>(2)?).unwrap_or(0),
                ))
            })?
            .collect::<Result<_, _>>()?;
        Ok(Some(Retrato {
            minimo: u64::try_from(minimo).unwrap_or(0),
            nodos,
        }))
    }

    /// Borra todos los análisis guardados.
    ///
    /// # Errors
    /// Los de escritura.
    pub fn olvidar_fotos(&mut self) -> Result<(), Error> {
        self.con.execute("DELETE FROM foto", [])?;
        Ok(())
    }

    /// Deja de sugerir una ruta.
    ///
    /// # Errors
    /// Los de escritura.
    pub fn ignorar(&mut self, r: &Path, fecha: i64) -> Result<(), Error> {
        self.con.execute(
            "INSERT OR IGNORE INTO ignorado (ruta, fecha) VALUES (?1, ?2)",
            params![bytes(r), fecha],
        )?;
        Ok(())
    }

    /// Vuelve a sugerirla. `false` si no estaba.
    ///
    /// # Errors
    /// Los de escritura.
    pub fn no_ignorar(&mut self, id: u32) -> Result<bool, Error> {
        Ok(self
            .con
            .execute("DELETE FROM ignorado WHERE id = ?1", [id])?
            > 0)
    }

    /// Lo que no se sugiere, de lo último a lo primero.
    ///
    /// # Errors
    /// Los de lectura.
    pub fn ignorados(&self) -> Result<Vec<Silenciado>, Error> {
        Ok(self
            .con
            .prepare_cached("SELECT id, ruta, fecha FROM ignorado ORDER BY id DESC")?
            .query_map([], |f| {
                Ok(Silenciado {
                    id: f.get(0)?,
                    ruta: ruta(f.get(1)?).unwrap_or_default(),
                    fecha: f.get(2)?,
                })
            })?
            .collect::<Result<_, _>>()?)
    }
}

/// Qué fotos olvidar, de más reciente a más antigua.
fn sobran(todas: &[(u32, i64)]) -> Vec<u32> {
    let mut quedan = 0;
    let mut dia = None;
    todas
        .iter()
        .enumerate()
        .filter(|(i, (_, fecha))| {
            let d = fecha.div_euclid(DIA);
            let se_queda = *i < RECIENTES || (dia != Some(d) && quedan < MAXIMO);
            if se_queda {
                quedan += 1;
                dia = Some(d);
            }
            !se_queda
        })
        .map(|(_, f)| f.0)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Registro;
    use diskspace_pruebas::Caja;

    #[test]
    fn guarda_compara_y_olvida() {
        let c = Caja::nueva().unwrap();
        let (mut r, _) = Registro::abrir(c.ruta()).unwrap();
        let raiz = Path::new("/ana");
        let x = Retrato {
            minimo: 5,
            nodos: vec![(0, "".into(), 30), (0, "a".into(), 20), (1, "b".into(), 9)],
        };
        let id = r.notas().guardar_foto(raiz, 1000, &x).unwrap();
        assert_eq!(r.notas().foto(raiz, id).unwrap(), Some(x.clone()));
        assert_eq!(r.notas().foto(Path::new("/otra"), id).unwrap(), None);
        for i in 1..40 {
            r.notas().guardar_foto(raiz, i * DIA, &x).unwrap();
        }
        r.notas().guardar_foto(Path::new("/otra"), 5, &x).unwrap();
        let v = r.notas().fotos(raiz).unwrap();
        assert_eq!((v.len(), v[0].fecha, v[0].en_disco), (MAXIMO, 39 * DIA, 30));
        r.notas().olvidar_fotos().unwrap();
        let n: u32 = r
            .con
            .query_row("SELECT count(*) FROM foto_nodo", [], |f| f.get(0))
            .unwrap();
        assert_eq!(n, 0, "los nodos se van con su foto");
    }

    #[test]
    fn en_un_mismo_dia_solo_quedan_las_ultimas() {
        let v: Vec<(u32, i64)> = (0..8)
            .map(|i| (i, 10 * DIA + 100 - i64::from(i)))
            .chain([(8, 9 * DIA + 5), (9, 9 * DIA)])
            .collect();
        assert_eq!(sobran(&v), [4, 5, 6, 7, 9]);
    }

    #[test]
    fn ignorar_no_repite_y_se_puede_deshacer() {
        let c = Caja::nueva().unwrap();
        let (mut r, _) = Registro::abrir(c.ruta()).unwrap();
        r.notas().ignorar(Path::new("/a"), 1).unwrap();
        r.notas().ignorar(Path::new("/a"), 2).unwrap();
        r.notas().ignorar(Path::new("/b"), 3).unwrap();
        let v = r.notas().ignorados().unwrap();
        assert_eq!((v.len(), v[1].fecha), (2, 1));
        assert!(r.notas().no_ignorar(v[1].id).unwrap());
        assert!(!r.notas().no_ignorar(v[1].id).unwrap());
        assert_eq!(r.notas().ignorados().unwrap()[0].ruta, Path::new("/b"));
    }
}
