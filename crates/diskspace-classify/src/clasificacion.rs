use crate::buscador::{Buscador, Vecindad};
use crate::esquema::Catalogo;
use crate::proteccion::{self, Motivo};
use crate::{Contexto, tipos};
use diskspace_core::Categoria;
use diskspace_scan::{Arbol, Indice, RAIZ, Totales, marca};
use std::collections::{HashMap, HashSet};

const NADIE: u32 = u32::MAX;
/// Carpetas que solo sirven de paso: `/`, `/home` y la personal.
const DE_PASO: u32 = u32::MAX - 1;

/// Algo con significado propio: una regla lo reconoció o cuelga de una carpeta
/// de paso.
#[derive(Debug, Clone)]
pub struct Unidad {
    /// Dónde empieza.
    pub nodo: Indice,
    /// Regla del catálogo.
    pub regla: Option<usize>,
    /// Otras unidades recortan trozos de dentro.
    pub contenedor: bool,
    /// Unidad que la contiene.
    pub dentro_de: Option<usize>,
    /// Sumas, sin lo recortado.
    pub total: Totales,
    /// Última modificación de su contenido, en segundos; 0 si no hay.
    pub fecha: u32,
    /// Lo que más ocupa dentro, según las extensiones.
    pub domina: Option<Categoria>,
}

/// Reparto del árbol entre unidades. Cada archivo pertenece a una sola.
#[derive(Debug, Default)]
pub struct Clasificacion {
    /// Unidades; una contenida va siempre después de quien la contiene.
    pub unidades: Vec<Unidad>,
    dueno: Vec<u32>,
    fechas: Vec<u32>,
    pub(crate) restado: HashMap<Indice, (Totales, u32)>,
    pub(crate) protegido: HashMap<Indice, (Indice, Motivo)>,
    pub(crate) nube: HashSet<Indice>,
}

impl Clasificacion {
    /// Clasifica el árbol, completo o parcial.
    #[must_use]
    #[allow(clippy::too_many_lines)]
    pub fn nueva(a: &Arbol, c: &Contexto, catalogo: &Catalogo) -> Self {
        let b = Buscador::nuevo(catalogo, c);
        let n = u32::try_from(a.len()).unwrap_or(NADIE);
        let mut r = Self {
            dueno: vec![NADIE; a.len()],
            fechas: vec![0; a.len()],
            ..Self::default()
        };
        let mut pesos: Vec<HashMap<Categoria, u64>> = Vec::new();
        // Quien contiene un archivo delator (`pyvenv.cfg`) aparece antes que él.
        let mut delatadas = HashSet::new();
        for i in 1..n {
            let v = a.ver(i);
            if a.vivo(i)
                && v.nombre.len() < 40
                && v.nombre.to_str().is_some_and(|s| b.delatores.contains(s))
            {
                delatadas.extend(a.padre(i));
            }
        }
        r.dueno[RAIZ as usize] = DE_PASO;
        let mut madre = (RAIZ, String::new());
        for i in 1..n {
            if !a.vivo(i) {
                continue;
            }
            let Some(padre) = a.padre(i) else { continue };
            let v = a.ver(i);
            let texto = v.nombre.to_string_lossy();
            let carpeta = v.es(marca::CARPETA);
            if v.es(marca::NUBE) {
                r.subir_nube(a, i);
            }
            if let Some(m) = proteccion::por_nombre(&texto) {
                r.subir_protegido(a, i, m);
            }
            let del_padre = r.dueno[padre as usize];
            let cerrado = r
                .unidades
                .get(del_padre as usize)
                .is_some_and(|u| !u.contenedor);
            let mut dueno = del_padre;
            if !cerrado {
                let nombre = c.so.nombre(&texto);
                if madre.0 != padre || i == 1 {
                    let m = if padre == RAIZ {
                        c.so.partes(&a.raiz().to_string_lossy())
                            .pop()
                            .unwrap_or_default()
                    } else {
                        c.so.nombre(&a.nombre(padre).to_string_lossy())
                    };
                    madre = (padre, m);
                }
                if carpeta
                    && proteccion::sospechosa(&nombre)
                    && let Some(m) = proteccion::protegida(&c.de_nodo(a, i), c)
                {
                    r.subir_protegido(a, i, m);
                }
                let regla = if b.posible(&nombre, &madre.1, carpeta, delatadas.contains(&i)) {
                    let hay = |donde: Indice, s: &str| {
                        let s = c.so.nombre(s);
                        a.hijos(donde)
                            .any(|h| c.so.nombre(&h.nombre.to_string_lossy()) == s)
                    };
                    let vec = Vecindad {
                        hermano: &|s| hay(padre, s),
                        dentro: &|s| hay(i, s),
                    };
                    b.regla(&c.de_nodo(a, i), carpeta, &vec)
                } else {
                    None
                };
                let de_paso = regla.is_none()
                    && del_padre == DE_PASO
                    && carpeta
                    && c.personal.starts_with(&c.de_nodo(a, i));
                if de_paso {
                    dueno = DE_PASO;
                } else if regla.is_some() || del_padre == DE_PASO {
                    dueno = u32::try_from(r.unidades.len()).unwrap_or(NADIE);
                    r.unidades.push(Unidad {
                        nodo: i,
                        regla,
                        contenedor: carpeta && regla.is_none_or(|x| catalogo.reglas[x].container),
                        dentro_de: Some(del_padre as usize).filter(|d| *d < r.unidades.len()),
                        total: Totales::default(),
                        fecha: 0,
                        domina: None,
                    });
                    pesos.push(HashMap::new());
                }
            }
            r.dueno[i as usize] = dueno;
            if !carpeta {
                r.fechas[i as usize] = u32::try_from(v.modificado).unwrap_or(0);
                if let (Some(p), Some(cat)) =
                    (pesos.get_mut(dueno as usize), tipos::por_extension(&texto))
                {
                    *p.entry(cat).or_default() += v.total.en_disco;
                }
            }
        }
        r.recortar(a);
        // Los hijos van después de su madre: de atrás adelante basta una pasada.
        for i in (1..n).rev() {
            if let Some(p) = a
                .padre(i)
                .filter(|p| a.vivo(i) && r.dueno[*p as usize] == r.dueno[i as usize])
            {
                r.fechas[p as usize] = r.fechas[p as usize].max(r.fechas[i as usize]);
            }
        }
        for (u, p) in pesos.iter().enumerate() {
            let nodo = r.unidades[u].nodo;
            r.unidades[u].total = r.neto(a, nodo);
            r.unidades[u].fecha = r.fechas[nodo as usize];
            // Con empates, el orden de la enumeración decide: siempre igual.
            r.unidades[u].domina = p
                .iter()
                .max_by_key(|(c, n)| (**n, **c as u8))
                .map(|(c, _)| *c);
        }
        r
    }

    /// Descuenta de cada contenedor lo que se llevan las unidades de dentro.
    fn recortar(&mut self, a: &Arbol) {
        for k in 0..self.unidades.len() {
            let Some(fuera) = self.unidades[k].dentro_de else {
                continue;
            };
            let nodo = self.unidades[k].nodo;
            let t = a.ver(nodo).total;
            // Lo que otra unidad ya le quitó a esta se descuenta desde aquella.
            let (raiz, mut i) = (self.unidades[fuera].nodo, a.padre(nodo));
            let mut directo = 1;
            while let Some(j) = i {
                let r = self.restado.entry(j).or_default();
                r.0.logico += t.logico;
                r.0.en_disco += t.en_disco;
                r.0.recuperable += t.recuperable;
                r.0.archivos += t.archivos;
                r.1 += std::mem::take(&mut directo);
                if j == raiz {
                    break;
                }
                i = a.padre(j);
            }
        }
    }

    /// Sumas de un nodo sin lo que pertenece a otras unidades.
    #[must_use]
    pub fn neto(&self, a: &Arbol, i: Indice) -> Totales {
        let mut t = a.ver(i).total;
        if let Some((r, _)) = self.restado.get(&i) {
            t.logico = t.logico.saturating_sub(r.logico);
            t.en_disco = t.en_disco.saturating_sub(r.en_disco);
            t.recuperable = t.recuperable.saturating_sub(r.recuperable);
            t.archivos = t.archivos.saturating_sub(r.archivos);
        }
        t
    }

    /// Unidad a la que pertenece un nodo.
    #[must_use]
    pub fn unidad_de(&self, i: Indice) -> Option<usize> {
        self.dueno
            .get(i as usize)
            .map(|d| *d as usize)
            .filter(|d| *d < self.unidades.len())
    }

    /// Última modificación del contenido, sin contar otras unidades.
    #[must_use]
    pub fn fecha(&self, i: Indice) -> u32 {
        self.fechas.get(i as usize).copied().unwrap_or(0)
    }

    fn subir_protegido(&mut self, a: &Arbol, i: Indice, m: Motivo) {
        let mut j = Some(i);
        while let Some(k) = j {
            if self.protegido.contains_key(&k) {
                break;
            }
            self.protegido.insert(k, (i, m));
            j = a.padre(k);
        }
    }

    fn subir_nube(&mut self, a: &Arbol, i: Indice) {
        let mut j = Some(i);
        while let Some(k) = j {
            if !self.nube.insert(k) {
                break;
            }
            j = a.padre(k);
        }
    }
}
