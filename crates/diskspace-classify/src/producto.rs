//! Preguntas sobre un análisis ya clasificado: reunir una cantidad, buscar,
//! ver los proyectos y elegir qué archivos comparar.

use crate::consulta::{Filtro, Peticion, plegar};
use crate::esquema::{Accion, Catalogo, Regla};
use crate::modelo::{Hijos, REALES, corto, iguales, rellenar};
use crate::{Contexto, Modelo, tipos};
use diskspace_core::{
    Artefacto, Busqueda, Capa, Categoria, Coste, Elegido, Hallazgo, Orden, Proyecto, Resultados,
    Reunion, Textos, Unidades, Veredicto, nombre_visible, ruta_visible,
};
use diskspace_scan::{Arbol, Indice, RAIZ, marca};
use std::cmp::Reverse;
use std::collections::{BTreeMap, HashSet};
use std::path::PathBuf;

/// Un proyecto y su ruta real, para mirar después su repositorio.
#[derive(Debug, Clone)]
pub struct EnProyecto {
    /// Lo que se enseña, aún sin estado de Git.
    pub vista: Proyecto,
    /// Dónde está.
    pub ruta: PathBuf,
}

/// Una capa que se podría retirar para llegar a una cantidad.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Pieza {
    k: usize,
    bytes: u64,
    grado: (Veredicto, Coste),
}

fn coste(r: &Regla) -> Coste {
    match r.text.as_str() {
        "cache" | "temporales" | "registros" | "volcados" => Coste::Nada,
        "cache-paquetes" | "almacen-paquetes" | "dependencias" | "instaladores" => Coste::Descarga,
        "compilacion" => Coste::Trabajo,
        _ => Coste::Mucho,
    }
}

/// Elige las piezas de menor riesgo y, a igual riesgo, de menor coste, sin que
/// sobre ninguna. Si no alcanzan, las devuelve todas.
///
/// Se toman grados enteros hasta el que cubre lo que falta. De ese, la pieza
/// más pequeña que baste; si ninguna basta sola, la mayor, y se repite.
/// Después se quita lo que haya quedado de más, empezando por lo más costoso.
fn elegir(mut piezas: Vec<Pieza>, objetivo: u64) -> Vec<Pieza> {
    piezas.retain(|p| p.bytes > 0);
    piezas.sort_by_key(|p| (p.grado, p.bytes, p.k));
    let mut grados: BTreeMap<_, Vec<Pieza>> = BTreeMap::new();
    for p in piezas {
        grados.entry(p.grado).or_default().push(p);
    }
    let mut v: Vec<Pieza> = Vec::new();
    let mut falta = objetivo;
    for mut g in grados.into_values() {
        while falta > 0 && !g.is_empty() {
            let suma: u64 = g.iter().map(|p| p.bytes).sum();
            if suma <= falta {
                falta -= suma;
                v.append(&mut g);
                break;
            }
            // Ordenadas de menor a mayor.
            let i = g.partition_point(|p| p.bytes < falta).min(g.len() - 1);
            let p = g.remove(i);
            falta = falta.saturating_sub(p.bytes);
            v.push(p);
        }
    }
    let mut total: u64 = v.iter().map(|p| p.bytes).sum();
    v.sort_by_key(|p| (Reverse(p.grado), p.bytes, p.k));
    v.retain(|p| {
        let sobra = total - p.bytes >= objetivo;
        if sobra {
            total -= p.bytes;
        }
        !sobra
    });
    v.sort_by_key(|p| (p.grado, Reverse(p.bytes), p.k));
    v
}

impl Modelo {
    /// Marca lo que la persona ha pedido no volver a sugerir.
    pub fn ignorar(&mut self, a: &Arbol, nodos: &[Indice]) {
        self.ignorados = nodos.iter().copied().collect();
        self.sobre_ignorados.clear();
        for i in nodos {
            let mut j = a.padre(*i);
            while let Some(k) = j.filter(|k| self.sobre_ignorados.insert(*k)) {
                j = a.padre(k);
            }
        }
        for k in 0..self.filas.len() {
            let si = match &self.filas[k].hijos {
                Hijos::Unidad(u) => self.ignorado(a, self.clas.unidades[*u].nodo),
                Hijos::Capas(v) => v.iter().all(|id| {
                    // Las unidades van delante: su marca ya está puesta.
                    self.nodo(*id).is_some_and(|i| self.ignorado(a, i))
                }),
            };
            self.filas[k].capa.ignorada = si;
        }
    }

    pub(crate) fn ignorado(&self, a: &Arbol, i: Indice) -> bool {
        if self.ignorados.is_empty() {
            return false;
        }
        std::iter::successors(Some(i), |j| a.padre(*j)).any(|j| self.ignorados.contains(&j))
    }

    /// Qué retirar para llegar a `objetivo` bytes, sin contar con lo que solo
    /// puede decidir la persona.
    #[must_use]
    pub fn reunir_para(&self, a: &Arbol, catalogo: &Catalogo, objetivo: u64) -> Reunion {
        let mut piezas = Vec::new();
        let (mut con_herramienta, mut personal) = (0, 0);
        for (k, u) in self.clas.unidades.iter().enumerate() {
            let capa = &self.filas[k].capa;
            if capa.ignorada || self.sobre_ignorados.contains(&u.nodo) {
                continue;
            }
            let regla = u.regla.map(|r| &catalogo.reglas[r]);
            match (regla, capa.veredicto) {
                (_, Veredicto::DecideTu) => personal += capa.recuperable,
                (Some(r), Veredicto::Listo | Veredicto::Regenerable) => {
                    if matches!(r.action, Accion::OfficialTool { .. }) {
                        con_herramienta += capa.recuperable;
                    } else {
                        piezas.push(Pieza {
                            k,
                            bytes: capa.recuperable,
                            grado: (capa.veredicto, coste(r)),
                        });
                    }
                }
                _ => {}
            }
        }
        let v = elegir(piezas, objetivo);
        let elegidos: Vec<Elegido> = v
            .iter()
            .filter_map(|p| {
                let u = &self.clas.unidades[p.k];
                let r = &catalogo.reglas[u.regla?];
                let nombre = nombre_visible(&a.nombre(u.nodo));
                let vuelve = rellenar(r, catalogo, &nombre, |t| &t.recover);
                let (es, en) = motivo(p.grado);
                Some(Elegido {
                    capa: self.filas[p.k].capa.clone(),
                    ruta: ruta_visible(&a.ruta(u.nodo)),
                    coste: p.grado.1,
                    porque: Textos {
                        es: format!("{es} {}", vuelve.es),
                        en: format!("{en} {}", vuelve.en),
                    },
                })
            })
            .collect();
        Reunion {
            objetivo,
            reunido: elegidos.iter().map(|e| e.capa.recuperable).sum(),
            es_maximo: elegidos.iter().any(|e| e.capa.recuperable_es_maximo),
            elegidos,
            con_herramienta,
            personal,
        }
    }

    /// Busca en todo lo analizado. La interfaz lo pide por páginas.
    pub fn buscar(&mut self, a: &Arbol, c: &Contexto, q: &Busqueda, u: Unidades) -> Resultados {
        let clave = Busqueda {
            desde: 0,
            cuantos: 0,
            ..q.clone()
        };
        if self.hallado.as_ref().is_none_or(|h| h.0 != clave) {
            let p = Peticion::leer(&q.texto, u);
            let mut v = if p.vacia() {
                Vec::new()
            } else {
                self.cribar(a, c, &p)
            };
            self.ordenar(a, &mut v, q.orden, q.desc);
            self.hallado = Some((clave, p, v));
        }
        let Some((_, p, v)) = &self.hallado else {
            return Resultados {
                total: 0,
                hallazgos: Vec::new(),
                dudas: Vec::new(),
            };
        };
        let desde = (q.desde as usize).min(v.len());
        let hasta = desde
            .saturating_add(q.cuantos.min(1000) as usize)
            .min(v.len());
        Resultados {
            total: corto(v.len() as u64),
            hallazgos: v[desde..hasta]
                .iter()
                .filter_map(|i| {
                    let capa = self.de_nodo(a, c, *i)?;
                    Some(Hallazgo {
                        lugar: a
                            .padre(*i)
                            .map(|p| ruta_visible(&a.ruta(p)))
                            .unwrap_or_default(),
                        linaje: self.linaje(a, c, &capa),
                        capa,
                    })
                })
                .collect(),
            dudas: p.dudas.clone(),
        }
    }

    /// Capas que contienen a otra, de dentro afuera.
    fn linaje(&self, a: &Arbol, c: &Contexto, capa: &Capa) -> Vec<u32> {
        std::iter::successors(capa.padre, |p| self.capa(a, c, *p).and_then(|x| x.padre)).collect()
    }

    fn cribar(&self, a: &Arbol, c: &Contexto, p: &Peticion) -> Vec<Indice> {
        let n = corto(a.len() as u64);
        let carpetas = p.con_carpetas();
        // Dentro de una carpeta que ya encaja, todo encaja: se hereda.
        let rutas: Vec<&str> = p
            .filtros
            .iter()
            .filter_map(|(f, _)| match f {
                Filtro::Ruta(r) => Some(r.as_str()),
                _ => None,
            })
            .collect();
        let raiz = plegar(&ruta_visible(a.raiz())).replace('\\', "/");
        let mut dentro: Vec<Vec<bool>> = rutas
            .iter()
            .map(|r| {
                let mut v = vec![false; a.len()];
                v[RAIZ as usize] = raiz.contains(r);
                v
            })
            .collect();
        let mut r = Vec::new();
        for i in 1..n {
            if !a.vivo(i) {
                continue;
            }
            let nombre = std::cell::OnceCell::new();
            let nombre = || nombre.get_or_init(|| plegar(&a.nombre(i).to_string_lossy()));
            for (texto, d) in rutas.iter().zip(&mut dentro) {
                // Si encaja por primera vez aquí, su final está en este nombre.
                let fin = texto.trim_end_matches('/');
                let ultimo = fin.rsplit('/').next().unwrap_or(fin);
                d[i as usize] = a.padre(i).is_some_and(|p| d[p as usize])
                    || (nombre().contains(ultimo)
                        && (!texto.contains('/')
                            || (plegar(&ruta_visible(&a.ruta(i))).replace('\\', "/") + "/")
                                .contains(texto)));
            }
            let v = a.ver(i);
            let carpeta = v.es(marca::CARPETA);
            if carpeta && !carpetas {
                continue;
            }
            let Some(k) = self.clas.unidad_de(i) else {
                continue;
            };
            let mut ruta = 0;
            let cumple = p.filtros.iter().all(|(f, no)| {
                let si = match f {
                    Filtro::Nombre(s) => nombre().contains(s.as_str()),
                    Filtro::Ruta(_) => {
                        ruta += 1;
                        dentro[ruta - 1][i as usize]
                    }
                    Filtro::Tamano(l) => l.cumple(self.clas.neto(a, i).en_disco),
                    Filtro::Edad(l) => {
                        let hace = self.ahora - self.fecha(self.clas.fecha(i), v.modificado) / 1000;
                        l.cumple(u64::try_from(hace).unwrap_or(0))
                    }
                    Filtro::Carpeta(x) => *x == carpeta,
                    Filtro::Tipo(t) => *t == self.categoria(a, i, k),
                    Filtro::Veredicto(x) => {
                        self.de_nodo(a, c, i).is_some_and(|c| c.veredicto == *x)
                    }
                };
                si != *no
            });
            if cumple {
                r.push(i);
            }
        }
        r
    }

    fn categoria(&self, a: &Arbol, i: Indice, k: usize) -> Categoria {
        let suya = self.filas[k].capa.categoria;
        if self.clas.unidades[k].contenedor && !a.ver(i).es(marca::CARPETA) {
            return tipos::por_extension(&a.nombre(i).to_string_lossy()).unwrap_or(suya);
        }
        suya
    }

    fn ordenar(&self, a: &Arbol, v: &mut [Indice], orden: Orden, desc: bool) {
        let numero = |i: Indice| -> i64 {
            let con_signo = |n: u64| i64::try_from(n).unwrap_or(i64::MAX);
            match orden {
                Orden::Fecha => self.fecha(self.clas.fecha(i), a.ver(i).modificado),
                Orden::Elementos => con_signo(self.clas.neto(a, i).archivos),
                Orden::Recuperable => con_signo(self.clas.neto(a, i).recuperable),
                Orden::EnDisco | Orden::Nombre => con_signo(self.clas.neto(a, i).en_disco),
            }
        };
        match (orden, desc) {
            (Orden::Nombre, _) => {
                v.sort_by_cached_key(|i| a.nombre(*i).to_string_lossy().to_lowercase());
                if desc {
                    v.reverse();
                }
            }
            (_, true) => v.sort_by_cached_key(|i| (Reverse(numero(*i)), *i)),
            (_, false) => v.sort_by_cached_key(|i| (numero(*i), *i)),
        }
    }

    /// Archivos que tiene sentido comparar entre sí: los de la persona, desde
    /// `minimo` bytes. No entra en repositorios, paquetes, carpetas ocultas ni
    /// datos de programas: allí una copia suele hacer falta donde está.
    #[must_use]
    pub fn comparables(&self, a: &Arbol, c: &Contexto, minimo: u64) -> Vec<(Indice, u64)> {
        use Categoria as C;
        let n = corto(a.len() as u64);
        let mut veto = vec![false; a.len()];
        for i in 1..n {
            if a.vivo(i)
                && *a.nombre(i) == *".git"
                && let Some(p) = a.padre(i)
            {
                // Hay quien guarda su configuración con Git en su carpeta personal.
                veto[p as usize] = !c.personal.starts_with(&c.de_nodo(a, p));
            }
        }
        let mut r = Vec::new();
        for i in 1..n {
            if !a.vivo(i) {
                continue;
            }
            let v = a.ver(i);
            let oculto = v.nombre.as_encoded_bytes().first() == Some(&b'.');
            veto[i as usize] |= oculto
                || v.es(marca::PAQUETE)
                || self.ignorados.contains(&i)
                || a.padre(i).is_some_and(|p| veto[p as usize]);
            let no = marca::CARPETA
                | marca::ENLACE
                | marca::OTRO
                | marca::NUBE
                | marca::ENLACE_DURO
                | marca::REPETIDO;
            if veto[i as usize] || v.marcas & no != 0 || v.total.logico < minimo.max(1) {
                continue;
            }
            let Some(k) = self.clas.unidad_de(i) else {
                continue;
            };
            let ajeno = matches!(
                self.filas[k].capa.categoria,
                C::DatosApps
                    | C::Papelera
                    | C::Sistema
                    | C::Aplicaciones
                    | C::Juegos
                    | C::CopiasSeguridad
                    | C::Contenedores
                    | C::DependenciasDesarrollo
                    | C::ArtefactosCompilacion
            );
            if !ajeno
                && self
                    .de_nodo(a, c, i)
                    .is_some_and(|x| x.veredicto == Veredicto::DecideTu)
            {
                r.push((i, v.total.logico));
            }
        }
        r
    }

    /// Proyectos: repositorios Git y carpetas con algo que se puede volver a
    /// crear. No entra en carpetas ocultas: son de programas.
    #[must_use]
    pub fn proyectos(&self, a: &Arbol, catalogo: &Catalogo) -> Vec<EnProyecto> {
        let n = corto(a.len() as u64);
        let visible = |i: Indice| {
            std::iter::successors(Some(i), |j| a.padre(*j))
                .take_while(|j| *j != RAIZ)
                .all(|j| a.nombre(j).as_encoded_bytes().first() != Some(&b'.'))
        };
        let abierto = |i: Indice| {
            self.clas
                .unidad_de(i)
                .is_none_or(|k| self.clas.unidades[k].contenedor)
        };
        let mut raices: BTreeMap<Indice, Vec<usize>> = BTreeMap::new();
        for i in 1..n {
            if a.vivo(i)
                && *a.nombre(i) == *".git"
                && a.ver(i).es(marca::CARPETA)
                && let Some(p) = a.padre(i).filter(|p| visible(*p) && abierto(*p))
            {
                raices.insert(p, Vec::new());
            }
        }
        let repos: HashSet<Indice> = raices.keys().copied().collect();
        for (k, u) in self.clas.unidades.iter().enumerate() {
            let regla = u.regla.map(|r| &catalogo.reglas[r]).filter(|r| {
                let m = &r.r#match;
                (m.dir_name.is_some() || m.any_dir)
                    && matches!(
                        r.category,
                        Categoria::DependenciasDesarrollo | Categoria::ArtefactosCompilacion
                    )
            });
            let (Some(_), Some(p)) = (regla, a.padre(u.nodo)) else {
                continue;
            };
            let repo = std::iter::successors(Some(p), |j| a.padre(*j)).find(|j| repos.contains(j));
            let p = repo.unwrap_or(p);
            if visible(p) {
                raices.entry(p).or_default().push(k);
            }
        }
        // Lo que ocupa cada proyecto, sin lo que se cuenta en otro sitio.
        let bruto = |i: Indice| a.ver(i).total.en_disco;
        let mut propio: BTreeMap<Indice, u64> = raices.keys().map(|r| (*r, bruto(*r))).collect();
        for (r, artefactos) in &raices {
            let fuera = std::iter::successors(a.padre(*r), |j| a.padre(*j))
                .find(|j| raices.contains_key(j));
            let suyo: u64 = artefactos
                .iter()
                .map(|k| bruto(self.clas.unidades[*k].nodo))
                .sum();
            for (de, quita) in [(Some(*r), suyo), (fuera, bruto(*r))] {
                if let Some(x) = de.and_then(|d| propio.get_mut(&d)) {
                    *x = x.saturating_sub(quita);
                }
            }
        }
        let mut v: Vec<EnProyecto> = raices
            .into_iter()
            .map(|(i, artefactos)| {
                let ruta = a.ruta(i);
                let mut artefactos: Vec<Artefacto> = artefactos
                    .into_iter()
                    .filter_map(|k| self.artefacto(a, catalogo, k, &ruta))
                    .collect();
                artefactos.sort_by_key(|x| (Reverse(x.capa.en_disco), x.capa.id));
                EnProyecto {
                    vista: Proyecto {
                        id: REALES + i,
                        nombre: ruta
                            .file_name()
                            .map_or_else(|| ruta_visible(&ruta), nombre_visible),
                        ruta: ruta_visible(&ruta),
                        fecha: self.fecha(self.clas.fecha(i), a.ver(i).modificado),
                        propio: propio.get(&i).copied().unwrap_or(0),
                        artefactos,
                        git: None,
                    },
                    ruta,
                }
            })
            .collect();
        let suma =
            |p: &EnProyecto| -> u64 { p.vista.artefactos.iter().map(|x| x.capa.en_disco).sum() };
        v.sort_by_key(|p| (Reverse(suma(p)), Reverse(p.vista.propio), p.vista.id));
        v
    }

    fn artefacto(
        &self,
        a: &Arbol,
        catalogo: &Catalogo,
        k: usize,
        proyecto: &std::path::Path,
    ) -> Option<Artefacto> {
        let u = &self.clas.unidades[k];
        let r = &catalogo.reglas[u.regla?];
        let ruta = a.ruta(u.nodo);
        let nombre = nombre_visible(&a.nombre(u.nodo));
        Some(Artefacto {
            capa: Capa {
                nombre: iguales(nombre.clone()),
                ..self.filas[k].capa.clone()
            },
            lugar: ruta_visible(ruta.strip_prefix(proyecto).unwrap_or(&ruta)),
            recuperar: rellenar(r, catalogo, &nombre, |t| &t.recover),
            coste: coste(r),
        })
    }
}

fn motivo((v, c): (Veredicto, Coste)) -> (&'static str, &'static str) {
    match (v, c) {
        (Veredicto::Listo, _) => (
            "No he encontrado nada que lo use.",
            "I found nothing using it.",
        ),
        (_, Coste::Nada) => (
            "Lo que está listo no llega, y esto no te pide hacer nada.",
            "What is ready is not enough, and this asks nothing of you.",
        ),
        (_, Coste::Descarga) => (
            "Lo que cuesta menos no llega; esto se vuelve a descargar.",
            "Cheaper options are not enough; this can be downloaded again.",
        ),
        (_, Coste::Trabajo) => (
            "Lo que cuesta menos no llega; esto se vuelve a generar.",
            "Cheaper options are not enough; this can be built again.",
        ),
        (_, Coste::Mucho) => (
            "Lo que cuesta menos no llega; recuperar esto lleva más tiempo.",
            "Cheaper options are not enough; getting this back takes longer.",
        ),
    }
}

#[cfg(test)]
#[path = "pruebas_producto.rs"]
mod pruebas;
