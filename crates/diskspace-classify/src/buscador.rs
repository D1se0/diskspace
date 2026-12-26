use crate::camino::{Contexto, encaja};
use crate::esquema::{Catalogo, Regla};
use crate::{So, proteccion};
use std::collections::{HashMap, HashSet};

/// Lo que una regla puede preguntar sobre el entorno de una carpeta.
pub(crate) struct Vecindad<'a> {
    pub hermano: &'a dyn Fn(&str) -> bool,
    pub dentro: &'a dyn Fn(&str) -> bool,
}

/// Reglas preparadas para un equipo concreto.
pub(crate) struct Buscador<'a> {
    pub reglas: &'a [Regla],
    c: &'a Contexto,
    /// Patrones terminados en un nombre, por ese nombre.
    fijas: HashMap<String, Vec<(usize, Vec<String>)>>,
    /// Patrones terminados en `*`, por el nombre de la carpeta que los contiene.
    comodines: HashMap<String, Vec<(usize, Vec<String>)>>,
    nombres: HashMap<String, Vec<usize>>,
    cualquiera: Vec<usize>,
    extensiones: HashMap<&'a str, Vec<(usize, Vec<String>)>>,
    /// Nombres que delatan a una carpeta de `any_dir`.
    pub delatores: HashSet<String>,
}

impl<'a> Buscador<'a> {
    pub fn nuevo(catalogo: &'a Catalogo, c: &'a Contexto) -> Self {
        let mut b = Self {
            reglas: &catalogo.reglas,
            c,
            fijas: HashMap::new(),
            comodines: HashMap::new(),
            nombres: HashMap::new(),
            cualquiera: Vec::new(),
            extensiones: HashMap::new(),
            delatores: HashSet::new(),
        };
        for (i, r) in catalogo.reglas.iter().enumerate() {
            let m = &r.r#match;
            if let Some(p) = &m.paths {
                let propias = match c.so {
                    So::Linux => &p.linux,
                    So::MacOs => &p.macos,
                    So::Windows => &p.windows,
                };
                for patron in p.all.iter().chain(propias).map(|p| c.expandir(p)) {
                    match patron.as_slice() {
                        [.., madre, ultimo] if ultimo == "*" => b
                            .comodines
                            .entry(madre.clone())
                            .or_default()
                            .push((i, patron)),
                        [.., ultimo] => {
                            b.fijas.entry(ultimo.clone()).or_default().push((i, patron))
                        }
                        [] => {}
                    }
                }
            }
            if let Some(n) = &m.dir_name {
                b.nombres.entry(c.so.nombre(n)).or_default().push(i);
            }
            if m.any_dir {
                b.cualquiera.push(i);
                b.delatores
                    .extend(m.requires_inside.iter().map(|n| c.so.nombre(n)));
            }
            if let Some(bajo) = &m.under {
                for e in &m.extensions {
                    b.extensiones
                        .entry(e)
                        .or_default()
                        .push((i, c.expandir(bajo)));
                }
            }
        }
        b
    }

    /// Descarta casi todo sin construir la ruta.
    pub fn posible(&self, nombre: &str, madre: &str, carpeta: bool, delatada: bool) -> bool {
        self.fijas.contains_key(nombre)
            || self.comodines.contains_key(madre)
            || (carpeta && (delatada || self.nombres.contains_key(nombre)))
            || (!carpeta && self.extension(nombre).is_some())
    }

    fn extension(&self, nombre: &str) -> Option<&Vec<(usize, Vec<String>)>> {
        let (_, e) = nombre.rsplit_once('.')?;
        self.extensiones.get(e.to_ascii_lowercase().as_str())
    }

    /// La regla que reconoce esta ruta: primero las rutas exactas, luego los
    /// nombres con contexto y al final los comodines.
    pub fn regla(&self, ruta: &[String], carpeta: bool, v: &Vecindad<'_>) -> Option<usize> {
        let nombre = ruta.last()?;
        let en = |l: Option<&Vec<(usize, Vec<String>)>>| {
            l.and_then(|l| l.iter().find(|(_, p)| encaja(p, ruta)).map(|x| x.0))
        };
        if let Some(i) = en(self.fijas.get(nombre)) {
            return Some(i);
        }
        // Por el nombre solo no se reconoce nada que ya esté protegido.
        let libre = || proteccion::protegida(ruta, self.c).is_none();
        if carpeta {
            let candidatas = self
                .nombres
                .get(nombre)
                .into_iter()
                .flatten()
                .chain(&self.cualquiera);
            for i in candidatas {
                let m = &self.reglas[*i].r#match;
                if m.requires_sibling.iter().all(|s| (v.hermano)(s))
                    && (m.requires_any_sibling.is_empty()
                        || m.requires_any_sibling.iter().any(|s| (v.hermano)(s)))
                    && m.requires_inside.iter().all(|s| (v.dentro)(s))
                    && libre()
                {
                    return Some(*i);
                }
            }
        } else if let Some((i, _)) = self.extension(nombre).and_then(|l| {
            l.iter()
                .find(|(_, bajo)| ruta.starts_with(bajo) && ruta.len() > bajo.len())
        }) && libre()
        {
            return Some(*i);
        }
        let madre = ruta.len().checked_sub(2).and_then(|k| ruta.get(k))?;
        en(self.comodines.get(madre))
    }
}
