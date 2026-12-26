//! Duplicados: buscarlos, enseñarlos y preparar su retirada.

use crate::limpieza::{R, rechazo, refrescar};
use crate::{Resultado, Sesion, cerrojo};
use diskspace_core::{
    AvanceCopias, Categoria, Copia, Copias, EstadoEvidencia, Evidencia, GrupoCopias,
    MotivoLimpieza as M, Plan, Rechazo, Textos, TipoEvidencia, ruta_visible,
};
use diskspace_dupes::{Archivo, Progreso, buscar};
use diskspace_scan::Indice;
use std::collections::HashSet;
use std::sync::atomic::Ordering;

/// Grupos que se envían; los demás se cuentan.
const GRUPOS: usize = 500;

/// Lo encontrado, por posición en el árbol.
pub(crate) struct Encontradas {
    serie: u64,
    grupos: Vec<(u64, Vec<Indice>)>,
    revisados: u32,
    sin_leer: u32,
    minimo: u64,
    cancelado: bool,
}

impl Encontradas {
    /// Los grupos que siguen teniendo dos o más, con su número.
    fn vivos<'a>(
        &'a self,
        r: &'a Resultado,
    ) -> impl Iterator<Item = (usize, u64, Vec<Indice>)> + 'a {
        let vale = self.serie == r.serie;
        self.grupos
            .iter()
            .enumerate()
            .filter(move |_| vale)
            .map(|(n, (bytes, v))| {
                let v = v.iter().copied();
                (n, *bytes, v.filter(|i| r.analisis.arbol.vivo(*i)).collect())
            })
            .filter(|(_, _, v): &(_, _, Vec<_>)| v.len() > 1)
    }
}

impl Sesion {
    /// Busca archivos con el mismo contenido, desde `minimo` bytes. Tarda lo
    /// que tarde en leerlos; mientras, se puede seguir preguntando.
    ///
    /// # Errors
    /// Si no hay ningún análisis.
    pub fn buscar_copias(&self, minimo: u64, avisar: &(dyn Fn(AvanceCopias) + Sync)) -> R<Copias> {
        self.parar_copias.store(false, Ordering::Relaxed);
        let (serie, archivos) = self
            .con_resultado(|r| {
                let a = &r.analisis.arbol;
                let v = r.modelo.comparables(a, &self.contexto, minimo);
                let v: Vec<Archivo> = v
                    .into_iter()
                    .map(|(clave, bytes)| Archivo {
                        clave,
                        ruta: a.ruta(clave),
                        bytes,
                    })
                    .collect();
                Some((r.serie, v))
            })
            .ok_or_else(|| rechazo("no hay ningún análisis"))?;
        let h = buscar(archivos, &self.parar_copias, &|p: Progreso| {
            avisar(AvanceCopias {
                hechos: p.hechos,
                total: p.total,
                leido: p.leido,
            });
        });
        *cerrojo(&self.copias) = Some(Encontradas {
            serie,
            grupos: h.grupos.into_iter().map(|g| (g.bytes, g.claves)).collect(),
            revisados: h.revisados,
            sin_leer: h.sin_leer,
            minimo,
            cancelado: h.cancelado,
        });
        self.copias()
            .ok_or_else(|| rechazo("el análisis ha cambiado mientras buscaba"))
    }

    /// Detiene la búsqueda de duplicados y se queda con lo encontrado.
    pub fn cancelar_copias(&self) {
        self.parar_copias.store(true, Ordering::Relaxed);
    }

    /// Los duplicados encontrados, sin lo que ya se ha retirado.
    #[must_use]
    pub fn copias(&self) -> Option<Copias> {
        self.con_resultado(|r| {
            let g = cerrojo(&self.copias);
            let e = g.as_ref().filter(|e| e.serie == r.serie)?;
            let mut c = Copias {
                grupos: Vec::new(),
                total: 0,
                sobrante: 0,
                es_maximo: r.analisis.es_maximo(),
                revisados: e.revisados,
                sin_leer: e.sin_leer,
                minimo: e.minimo,
                cancelado: e.cancelado,
            };
            let a = &r.analisis.arbol;
            for (n, bytes, v) in e.vivos(r) {
                c.total += 1;
                let mut copias: Vec<Copia> = v
                    .into_iter()
                    .filter_map(|i| {
                        Some(Copia {
                            capa: r.modelo.de_nodo(a, &self.contexto, i)?,
                            ruta: ruta_visible(&a.ruta(i)),
                        })
                    })
                    .collect();
                copias.sort_by_cached_key(|c| {
                    (postiza(&c.ruta), c.capa.fecha, c.ruta.len(), c.ruta.clone())
                });
                c.sobrante += copias
                    .iter()
                    .skip(1)
                    .map(|c| c.capa.recuperable)
                    .sum::<u64>();
                if c.grupos.len() < GRUPOS {
                    c.grupos.push(GrupoCopias {
                        id: u32::try_from(n).unwrap_or(u32::MAX),
                        bytes,
                        copias,
                    });
                }
            }
            Some(c)
        })
    }

    /// Prepara un plan que retira estas copias. De cada grupo tiene que quedar
    /// al menos una; se comprueba aquí y otra vez al ejecutar.
    ///
    /// # Errors
    /// Si alguna no es un duplicado encontrado, o si no quedaría ninguna.
    pub fn planificar_copias(&self, ids: &[u32]) -> R<Plan> {
        let candidatos = {
            let mut g = cerrojo(&self.resultado);
            let r = g
                .as_mut()
                .ok_or_else(|| rechazo("no hay ningún análisis"))?;
            refrescar(r);
            let r = &*r;
            let nodos: HashSet<Indice> = ids.iter().filter_map(|i| r.modelo.nodo(*i)).collect();
            let g = cerrojo(&self.copias);
            let mut v = Vec::new();
            for (_, _, grupo) in g.iter().flat_map(|e| e.vivos(r)) {
                let (se_van, quedan): (Vec<Indice>, Vec<Indice>) =
                    grupo.into_iter().partition(|i| nodos.contains(i));
                if se_van.is_empty() {
                    continue;
                }
                let a = &r.analisis.arbol;
                let testigos: Vec<_> = quedan.iter().map(|i| a.ruta(*i)).collect();
                let Some(queda) = testigos.first().map(|p| ruta_visible(p)) else {
                    return Err(Rechazo {
                        motivo: M::SinCopia,
                        detalle: Some(ruta_visible(&a.ruta(se_van[0]))),
                    });
                };
                for i in se_van {
                    let c = r
                        .modelo
                        .de_nodo(a, &self.contexto, i)
                        .and_then(|c| self.candidato(r, c.id));
                    let Some(mut c) = c else { continue };
                    c.categoria = Categoria::Duplicados;
                    c.testigos.clone_from(&testigos);
                    c.si_se_borra = Textos {
                        es: format!("Se queda otra copia idéntica en {queda}."),
                        en: format!("Another identical copy stays in {queda}."),
                    };
                    c.recuperar = Textos {
                        es: "Copiándola otra vez desde la que se queda.".into(),
                        en: "By copying it again from the one that stays.".into(),
                    };
                    c.evidencias.push(evidencia(&queda));
                    v.push(c);
                }
            }
            if v.len() != nodos.len() || nodos.len() != ids.len() {
                return Err(rechazo("algo de lo elegido ya no es un duplicado"));
            }
            v
        };
        if candidatos.is_empty() {
            return Err(rechazo("no hay nada elegido"));
        }
        self.con_taller(|t| t.planificar(candidatos))
    }

    /// Lo que la última búsqueda dice de una capa.
    pub(crate) fn evidencia_de_copia(&self, r: &Resultado, id: u32) -> Option<Evidencia> {
        let i = r.modelo.nodo(id)?;
        let g = cerrojo(&self.copias);
        let otra = g
            .as_ref()?
            .vivos(r)
            .find(|x| x.2.contains(&i))?
            .2
            .into_iter()
            .find(|j| *j != i)?;
        Some(evidencia(&ruta_visible(&r.analisis.arbol.ruta(otra))))
    }
}

fn evidencia(otra: &str) -> Evidencia {
    Evidencia::nueva(TipoEvidencia::CopiaUnica, EstadoEvidencia::AFavor).con(
        format!("Mismo contenido que {otra}."),
        format!("Same content as {otra}."),
    )
}

/// Señales de que una copia es la que sobra: no deciden nada, solo ordenan.
fn postiza(ruta: &str) -> bool {
    let r = ruta.to_lowercase().replace('\\', "/");
    let nombre = r.rsplit('/').next().unwrap_or(&r);
    let tronco = nombre.rsplit_once('.').map_or(nombre, |x| x.0);
    let numerada = tronco
        .strip_suffix(')')
        .and_then(|t| t.rsplit_once(" ("))
        .is_some_and(|x| x.1.parse::<u8>().is_ok());
    numerada
        || ["copia", "copy"]
            .iter()
            .any(|p| tronco.starts_with(p) || tronco.ends_with(p))
        || ["/downloads/", "/descargas/", "/desktop/", "/escritorio/"]
            .iter()
            .any(|p| r.contains(p))
}

#[cfg(test)]
mod tests {
    #[test]
    fn se_sugiere_conservar_el_original() {
        for si in [
            "/a/foto (1).jpg",
            "/a/foto - copia.jpg",
            "/a/Copy of foto.jpg",
            r"C:\Users\ana\Downloads\foto.jpg",
        ] {
            assert!(super::postiza(si), "{si}");
        }
        for no in ["/a/foto.jpg", "/a/foto (boda).jpg", "/a/fotocopiadora.pdf"] {
            assert!(!super::postiza(no), "{no}");
        }
    }
}
