//! Propuesta por cantidad, búsqueda, proyectos, comparación e ignorados.

use crate::comparar::{comparar, retratar};
use crate::limpieza::{R, rechazo};
use crate::{Sesion, cerrojo, segundos};
use diskspace_classify::CATALOGO;
use diskspace_core::{
    Busqueda, Cambio, Comparacion, Foto, Ignorado, Proyecto, Resultados, Reunion, Unidades,
    ruta_visible,
};
use diskspace_scan::{Arbol, Indice, RAIZ};
use diskspace_store::Silenciado;
use std::path::PathBuf;

/// Cambios que se envían; los demás se suman en el resto.
const CAMBIOS: usize = 300;

impl Sesion {
    /// Qué retirar para liberar `objetivo` bytes.
    #[must_use]
    pub fn reunir(&self, objetivo: u64) -> Option<Reunion> {
        self.con_resultado(|r| Some(r.modelo.reunir_para(&r.analisis.arbol, &CATALOGO, objetivo)))
    }

    /// Busca en todo lo analizado.
    #[must_use]
    pub fn buscar(&self, q: &Busqueda) -> Resultados {
        self.con_resultado(|r| {
            Some(r.modelo.buscar(
                &r.analisis.arbol,
                &self.contexto,
                q,
                Unidades::del_sistema(),
            ))
        })
        .unwrap_or(Resultados {
            total: 0,
            hallazgos: Vec::new(),
            dudas: Vec::new(),
        })
    }

    /// Los proyectos, con el estado de su repositorio leído ahora.
    #[must_use]
    pub fn proyectos(&self) -> Vec<Proyecto> {
        let v = self
            .con_resultado(|r| Some(r.modelo.proyectos(&r.analisis.arbol, &CATALOGO)))
            .unwrap_or_default();
        // Leer los repositorios lleva un rato: sin retener el análisis.
        v.into_iter()
            .map(|p| Proyecto {
                git: diskspace_evidence::estado_git(&p.ruta),
                ..p.vista
            })
            .collect()
    }

    /// Ruta real de una capa, para enseñarla en el explorador de archivos. Si
    /// reúne varios sitios, la carpeta que los contiene a todos.
    #[must_use]
    pub fn ruta_de(&self, id: u32) -> Option<PathBuf> {
        self.con_resultado(|r| {
            let a = &r.analisis.arbol;
            let mut v = r.modelo.nodos(id).into_iter().map(|i| a.ruta(i));
            let mut comun = v.next()?;
            for p in v {
                while !p.starts_with(&comun) && comun.pop() {}
            }
            Some(comun)
        })
    }

    /// Guarda lo mayor del análisis actual para compararlo otro día. Si no se
    /// puede, no pasa nada más que no poder comparar.
    pub fn recordar(&self) {
        let foto = self.con_resultado(|r| {
            let nuevo = !r.analisis.cancelado && r.foto.is_none();
            nuevo.then(|| {
                let a = &r.analisis.arbol;
                (r.serie, a.raiz().to_owned(), r.ahora, retratar(a))
            })
        });
        let Some((serie, raiz, ahora, f)) = foto else {
            return;
        };
        let id = self.con_taller(|t| Ok(t.notas().guardar_foto(&raiz, ahora * 1000, &f)?));
        self.con_resultado(|r| {
            if r.serie == serie {
                r.foto = id.ok();
            }
            Some(())
        });
    }

    fn raiz(&self) -> R<(PathBuf, Option<u32>)> {
        self.con_resultado(|r| Some((r.analisis.arbol.raiz().to_owned(), r.foto)))
            .ok_or_else(|| rechazo("no hay ningún análisis"))
    }

    /// Análisis anteriores de la misma carpeta, del más reciente al más antiguo.
    ///
    /// # Errors
    /// Si no hay análisis o no se puede leer el registro.
    pub fn fotos(&self) -> R<Vec<Foto>> {
        let (raiz, actual) = self.raiz()?;
        let mut v = self.con_taller(|t| Ok(t.notas().fotos(&raiz)?))?;
        v.retain(|f| Some(f.id) != actual);
        Ok(v)
    }

    /// Qué ha cambiado desde un análisis anterior.
    ///
    /// # Errors
    /// Si ese análisis ya no está o no se puede leer.
    pub fn comparar(&self, id: u32) -> R<Comparacion> {
        let falta = || rechazo("ese análisis ya no está guardado");
        let (raiz, _) = self.raiz()?;
        let (foto, viejo) = self.con_taller(|t| {
            let n = t.notas();
            Ok((
                n.fotos(&raiz)?.into_iter().find(|f| f.id == id),
                n.foto(&raiz, id)?,
            ))
        })?;
        let (antes, viejo) = foto.zip(viejo).ok_or_else(falta)?;
        self.con_resultado(|r| {
            let a = &r.analisis.arbol;
            let (mut v, minimo, mut resto) = comparar(a, &viejo);
            resto += v
                .drain(CAMBIOS.min(v.len())..)
                .map(|d| d.diferencia)
                .sum::<i64>();
            Some(Comparacion {
                antes,
                en_disco: a.ver(RAIZ).total.en_disco,
                cambios: v
                    .into_iter()
                    .map(|d| Cambio {
                        ruta: ruta_visible(&d.ruta),
                        antes: d.antes,
                        ahora: d.ahora,
                        diferencia: d.diferencia,
                        capa: d.nodo.and_then(|i| r.modelo.de_nodo(a, &self.contexto, i)),
                    })
                    .collect(),
                minimo,
                resto,
            })
        })
        .ok_or_else(falta)
    }

    /// Borra los análisis guardados. No toca ningún archivo de la persona.
    ///
    /// # Errors
    /// Si no se puede escribir el registro.
    pub fn olvidar_fotos(&self) -> R<()> {
        self.con_taller(|t| Ok(t.notas().olvidar_fotos()?))?;
        self.con_resultado(|r| {
            r.foto = None;
            Some(())
        });
        Ok(())
    }

    fn silenciados(&self) -> Vec<Silenciado> {
        if let Some(v) = cerrojo(&self.silencio).as_ref() {
            return v.clone();
        }
        // Si no se puede leer, no se recuerda el fallo: se reintenta después.
        match self.con_taller(|t| Ok(t.notas().ignorados()?)) {
            Ok(v) => {
                *cerrojo(&self.silencio) = Some(v.clone());
                v
            }
            Err(_) => Vec::new(),
        }
    }

    pub(crate) fn nodos_ignorados(&self, a: &Arbol) -> Vec<Indice> {
        self.silenciados()
            .iter()
            .filter_map(|s| {
                if a.raiz().starts_with(&s.ruta) {
                    Some(RAIZ)
                } else {
                    a.buscar(&s.ruta)
                }
            })
            .collect()
    }

    /// Lo que no se sugiere, de lo último a lo primero.
    ///
    /// # Errors
    /// Si no se puede leer el registro.
    pub fn ignorados(&self) -> R<Vec<Ignorado>> {
        let v = self.con_taller(|t| Ok(t.notas().ignorados()?))?;
        Ok(v.into_iter()
            .map(|s| Ignorado {
                id: s.id,
                ruta: ruta_visible(&s.ruta),
                fecha: s.fecha,
            })
            .collect())
    }

    /// Deja de sugerir una capa.
    ///
    /// # Errors
    /// Si no existe o no se puede guardar.
    pub fn ignorar(&self, id: u32) -> R<()> {
        let rutas: Vec<PathBuf> = self
            .con_resultado(|r| {
                let a = &r.analisis.arbol;
                Some(r.modelo.nodos(id).into_iter().map(|i| a.ruta(i)).collect())
            })
            .filter(|v: &Vec<_>| !v.is_empty())
            .ok_or_else(|| rechazo("eso no se puede ignorar"))?;
        self.ignorar_rutas(&rutas)
    }

    /// Deja de sugerir estas rutas. Las da la terminal, no la interfaz.
    ///
    /// # Errors
    /// Si no se puede guardar.
    pub fn ignorar_rutas(&self, rutas: &[PathBuf]) -> R<()> {
        self.con_taller(|t| {
            for r in rutas {
                t.notas().ignorar(r, segundos() * 1000)?;
            }
            Ok(())
        })?;
        self.releer_ignorados();
        Ok(())
    }

    /// Vuelve a sugerir algo ignorado.
    ///
    /// # Errors
    /// Si no estaba o no se puede guardar.
    pub fn no_ignorar(&self, id: u32) -> R<()> {
        if !self.con_taller(|t| Ok(t.notas().no_ignorar(id)?))? {
            return Err(rechazo("eso no estaba ignorado"));
        }
        self.releer_ignorados();
        Ok(())
    }

    fn releer_ignorados(&self) {
        *cerrojo(&self.silencio) = None;
        // Fuera del cerrojo del análisis: leer el registro puede esperar.
        self.silenciados();
        self.con_resultado(|r| {
            let n = self.nodos_ignorados(&r.analisis.arbol);
            r.modelo.ignorar(&r.analisis.arbol, &n);
            Some(())
        });
    }
}

#[cfg(all(test, any(target_os = "linux", windows)))]
#[path = "pruebas_producto.rs"]
mod pruebas;
