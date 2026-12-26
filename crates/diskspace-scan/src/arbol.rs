use diskspace_platform::{Entrada, Identidad, Tipo};
use hashbrown::{DefaultHashBuilder, HashMap, HashTable};
use std::borrow::Cow;
use std::ffi::OsStr;
use std::hash::BuildHasher;
use std::path::{Path, PathBuf};

/// Posición de un nodo en el árbol.
pub type Indice = u32;
/// El nodo desde el que se analizó.
pub const RAIZ: Indice = 0;
const NADA: u32 = u32::MAX;

/// Propiedades de un nodo.
pub mod marca {
    /// Carpeta.
    pub const CARPETA: u16 = 1;
    /// Enlace simbólico o junction.
    pub const ENLACE: u16 = 1 << 1;
    /// Dispositivo, socket o tubería.
    pub const OTRO: u16 = 1 << 2;
    /// El contenido está en la nube.
    pub const NUBE: u16 = 1 << 3;
    /// Tiene más de un nombre.
    pub const ENLACE_DURO: u16 = 1 << 4;
    /// Otro nombre de un archivo ya contado: aquí ocupa cero.
    pub const REPETIDO: u16 = 1 << 5;
    /// Empieza otro volumen: no se ha entrado.
    pub const OTRO_VOLUMEN: u16 = 1 << 6;
    /// No se pudo leer entera.
    pub const INCOMPLETA: u16 = 1 << 7;
    /// Se presenta como una unidad (`.app` y similares).
    pub const PAQUETE: u16 = 1 << 8;
    /// Sustituido por un análisis posterior.
    pub(crate) const MUERTO: u16 = 1 << 9;
}

#[derive(Debug, Clone, Copy)]
struct Nodo {
    padre: u32,
    nombre: u32,
    /// Índice en `carpetas`, o `NADA`.
    carpeta: u32,
    largo: u16,
    marcas: u16,
    logico: u64,
    en_disco: u64,
    modificado: i64,
}

#[derive(Debug, Clone, Copy, Default)]
struct Carpeta {
    primero: u32,
    cuantos: u32,
    /// De ellos, los que ya no están.
    muertos: u32,
    total: Totales,
}

/// Sumas de una rama completa.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Totales {
    /// Lo que declaran medir los archivos, un nombre por archivo.
    pub logico: u64,
    /// Lo que ocupan.
    pub en_disco: u64,
    /// Lo que se liberaría al borrar la rama. Se calcula al terminar.
    pub recuperable: u64,
    /// Archivos, enlaces y otros elementos que no son carpetas.
    pub archivos: u64,
    /// Carpetas, sin contar la propia.
    pub carpetas: u64,
}

#[derive(Debug)]
struct Grupo {
    enlaces: Option<u64>,
    nodos: Vec<u32>,
}

/// Vista de un nodo.
#[derive(Debug, Clone)]
pub struct Vista<'a> {
    /// Posición.
    pub indice: Indice,
    /// Nombre original.
    pub nombre: Cow<'a, OsStr>,
    /// Combinación de [`marca`].
    pub marcas: u16,
    /// Sumas de la rama, o del propio archivo.
    pub total: Totales,
    /// Modificación, en segundos desde 1970.
    pub modificado: i64,
}

impl Vista<'_> {
    /// Comprueba una propiedad.
    #[must_use]
    pub fn es(&self, m: u16) -> bool {
        self.marcas & m != 0
    }
}

/// Árbol compacto: nodos en un vector y nombres sin repetir.
#[derive(Debug, Default)]
pub struct Arbol {
    raiz: PathBuf,
    nodos: Vec<Nodo>,
    carpetas: Vec<Carpeta>,
    letras: Vec<u8>,
    nombres: HashTable<(u32, u16)>,
    dispersion: DefaultHashBuilder,
    grupos: HashMap<Identidad, Grupo>,
    /// En Windows listar no dice cuántos nombres hay: se recuerda cada archivo.
    vistos: HashMap<Identidad, u32>,
}

impl Arbol {
    pub(crate) fn nuevo(raiz: PathBuf, e: &Entrada) -> Self {
        let mut a = Self {
            raiz,
            ..Self::default()
        };
        a.carpetas.push(Carpeta::default());
        a.carpetas[0].total.en_disco = e.en_disco;
        a.nodos.push(Nodo {
            padre: NADA,
            nombre: 0,
            carpeta: 0,
            largo: 0,
            marcas: marca::CARPETA,
            logico: 0,
            en_disco: e.en_disco,
            modificado: e.modificado,
        });
        a
    }

    /// Ruta canónica analizada.
    #[must_use]
    pub fn raiz(&self) -> &Path {
        &self.raiz
    }

    /// Nodos guardados, incluidos los sustituidos.
    #[must_use]
    pub fn len(&self) -> usize {
        self.nodos.len()
    }

    /// Un árbol siempre tiene al menos la raíz.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.nodos.is_empty()
    }

    fn internar(&mut self, nombre: &OsStr) -> (u32, u16) {
        let b = nombre.as_encoded_bytes();
        // Ningún sistema admite nombres de más de 64 KB.
        let largo = u16::try_from(b.len()).unwrap_or(u16::MAX);
        let b = &b[..usize::from(largo)];
        let h = self.dispersion.hash_one(b);
        let letras = &self.letras;
        let leer = |(o, n): (u32, u16)| &letras[o as usize..o as usize + usize::from(n)];
        if let Some(x) = self.nombres.find(h, |x| leer(*x) == b) {
            return *x;
        }
        let nuevo = (u32::try_from(letras.len()).unwrap_or(u32::MAX), largo);
        let d = &self.dispersion;
        self.nombres
            .insert_unique(h, nuevo, |x| d.hash_one(leer(*x)));
        self.letras.extend_from_slice(b);
        nuevo
    }

    /// Nombre del nodo tal como lo da el sistema.
    #[must_use]
    pub fn nombre(&self, i: Indice) -> Cow<'_, OsStr> {
        if i == RAIZ {
            return Cow::Borrowed(self.raiz.as_os_str());
        }
        let n = &self.nodos[i as usize];
        let b = &self.letras[n.nombre as usize..n.nombre as usize + usize::from(n.largo)];
        diskspace_platform::nombre_desde_bytes(b)
    }

    /// Ruta completa.
    #[must_use]
    pub fn ruta(&self, i: Indice) -> PathBuf {
        let mut partes = Vec::new();
        let mut j = i;
        while j != RAIZ {
            partes.push(self.nombre(j));
            j = self.nodos[j as usize].padre;
        }
        let mut r = self.raiz.clone();
        r.extend(partes.into_iter().rev().map(Cow::into_owned));
        r
    }

    /// Añade el contenido de una carpeta. Devuelve la posición del primero.
    pub(crate) fn anadir(&mut self, padre: Indice, entradas: &[(Entrada, u16)]) -> Indice {
        let primero = u32::try_from(self.nodos.len()).unwrap_or(NADA);
        let mut suma = Totales::default();
        for (e, extra) in entradas {
            let i = u32::try_from(self.nodos.len()).unwrap_or(NADA);
            let (nombre, largo) = self.internar(&e.nombre);
            let mut n = Nodo {
                padre,
                nombre,
                largo,
                carpeta: NADA,
                marcas: *extra,
                logico: e.logico,
                en_disco: e.en_disco,
                modificado: e.modificado,
            };
            if e.en_nube {
                n.marcas |= marca::NUBE;
            }
            match e.tipo {
                Tipo::Carpeta => {
                    n.marcas |= marca::CARPETA;
                    // El tamaño lógico de una carpeta no significa nada para el usuario.
                    n.logico = 0;
                    n.carpeta = u32::try_from(self.carpetas.len()).unwrap_or(NADA);
                    let total = Totales {
                        en_disco: n.en_disco,
                        ..Totales::default()
                    };
                    self.carpetas.push(Carpeta {
                        total,
                        ..Carpeta::default()
                    });
                    suma.carpetas += 1;
                }
                Tipo::Enlace => n.marcas |= marca::ENLACE,
                Tipo::Otro => n.marcas |= marca::OTRO,
                Tipo::Archivo => {}
            }
            if e.tipo != Tipo::Carpeta {
                suma.archivos += 1;
                if self.repetido(e, i) {
                    n.marcas |= marca::REPETIDO;
                    n.logico = 0;
                    n.en_disco = 0;
                }
            }
            suma.logico += n.logico;
            suma.en_disco += n.en_disco;
            self.nodos.push(n);
        }
        let c = self.nodos[padre as usize].carpeta as usize;
        self.carpetas[c].primero = primero;
        self.carpetas[c].cuantos = u32::try_from(entradas.len()).unwrap_or(NADA);
        self.propagar(padre, |t| {
            t.logico += suma.logico;
            t.en_disco += suma.en_disco;
            t.archivos += suma.archivos;
            t.carpetas += suma.carpetas;
        });
        primero
    }

    /// Registra la identidad y dice si el archivo ya se había contado.
    fn repetido(&mut self, e: &Entrada, i: u32) -> bool {
        match e.enlaces {
            Some(0 | 1) => false,
            Some(_) => {
                let g = self.grupos.entry(e.id).or_insert(Grupo {
                    enlaces: e.enlaces,
                    nodos: Vec::new(),
                });
                g.nodos.push(i);
                g.nodos.len() > 1
            }
            // Sistema de archivos sin identidad: no se puede saber.
            None if e.id.volumen == u64::MAX => false,
            None => {
                if let Some(g) = self.grupos.get_mut(&e.id) {
                    g.nodos.push(i);
                    return true;
                }
                if let Some(j) = self.vistos.insert(e.id, i) {
                    self.grupos.insert(
                        e.id,
                        Grupo {
                            enlaces: None,
                            nodos: vec![j, i],
                        },
                    );
                    return true;
                }
                false
            }
        }
    }

    fn propagar(&mut self, desde: Indice, mut f: impl FnMut(&mut Totales)) {
        let mut i = desde;
        while i != NADA {
            let n = self.nodos[i as usize];
            f(&mut self.carpetas[n.carpeta as usize].total);
            i = n.padre;
        }
    }

    pub(crate) fn marcar(&mut self, i: Indice, m: u16) {
        self.nodos[i as usize].marcas |= m;
    }

    /// Calcula lo recuperable. Un archivo con varios nombres solo se libera al
    /// borrar una rama que los contenga todos: se atribuye a su antecesor común.
    pub(crate) fn cerrar(&mut self) {
        // Con los nombres internados ya no hace falta la tabla.
        self.vistos = HashMap::new();
        for c in &mut self.carpetas {
            c.total.recuperable = 0;
        }
        let mut grupos = std::mem::take(&mut self.grupos);
        grupos.retain(|_, g| {
            g.nodos.retain(|i| !self.muerto(*i));
            !g.nodos.is_empty()
        });
        for g in grupos.values().filter(|g| g.nodos.len() > 1) {
            self.contar_en_el_primero(&g.nodos);
        }
        let mut comunes: Vec<(u32, u64)> = Vec::new();
        for g in grupos.values_mut() {
            let enlaces = *g.enlaces.get_or_insert_with(|| {
                diskspace_platform::numero_enlaces(&self.ruta(g.nodos[0])).unwrap_or(u64::MAX)
            });
            for i in &g.nodos {
                self.nodos[*i as usize].marcas |= marca::ENLACE_DURO;
            }
            if g.nodos.len() as u64 >= enlaces {
                let peso = g
                    .nodos
                    .iter()
                    .map(|i| self.nodos[*i as usize].en_disco)
                    .max()
                    .unwrap_or(0);
                comunes.push((self.antecesor_comun(&g.nodos), peso));
            }
        }
        self.grupos = grupos;
        for (i, peso) in comunes {
            let c = self.nodos[i as usize].carpeta;
            self.carpetas[c as usize].total.recuperable += peso;
        }
        // Todo hijo se guarda después de su padre: una pasada inversa basta.
        for i in (0..self.nodos.len()).rev() {
            let n = self.nodos[i];
            if n.marcas & marca::MUERTO != 0 {
                continue;
            }
            let propio = if n.carpeta != NADA {
                let c = &mut self.carpetas[n.carpeta as usize].total.recuperable;
                *c += n.en_disco;
                *c
            } else if n.marcas & marca::ENLACE_DURO != 0 {
                0
            } else {
                n.en_disco
            };
            if n.padre != NADA {
                let p = self.nodos[n.padre as usize].carpeta;
                self.carpetas[p as usize].total.recuperable += propio;
            }
        }
    }

    /// Entre varios nombres del mismo archivo cuenta siempre el primero por ruta.
    /// El orden en que se leen las carpetas cambia de un análisis a otro: sin
    /// esto, dos análisis iguales darían tamaños distintos a cada carpeta.
    fn contar_en_el_primero(&mut self, nodos: &[u32]) {
        let cuenta = |i: &&u32| self.nodos[**i as usize].marcas & marca::REPETIDO == 0;
        let Some(&antes) = nodos.iter().find(cuenta) else {
            return;
        };
        let Some(&ahora) = nodos.iter().min_by_key(|i| self.ruta(**i)) else {
            return;
        };
        if antes == ahora {
            return;
        }
        let a = self.nodos[antes as usize];
        let n = &mut self.nodos[antes as usize];
        (n.logico, n.en_disco) = (0, 0);
        n.marcas |= marca::REPETIDO;
        let n = &mut self.nodos[ahora as usize];
        (n.logico, n.en_disco) = (a.logico, a.en_disco);
        n.marcas &= !marca::REPETIDO;
        let destino = n.padre;
        self.propagar(a.padre, |t| {
            t.logico -= a.logico;
            t.en_disco -= a.en_disco;
        });
        self.propagar(destino, |t| {
            t.logico += a.logico;
            t.en_disco += a.en_disco;
        });
    }

    fn muerto(&self, i: u32) -> bool {
        self.nodos[i as usize].marcas & marca::MUERTO != 0
    }

    fn antecesor_comun(&self, nodos: &[u32]) -> u32 {
        let mut comun = self.nodos[nodos[0] as usize].padre;
        for i in &nodos[1..] {
            let mut j = self.nodos[*i as usize].padre;
            // Los padres tienen siempre un índice menor que sus hijos.
            while comun != j {
                if comun > j {
                    comun = self.nodos[comun as usize].padre;
                } else {
                    j = self.nodos[j as usize].padre;
                }
            }
        }
        comun
    }

    /// Vacía una carpeta para volver a analizarla.
    ///
    /// Límite conocido: si un archivo de fuera tenía un solo nombre y dentro de
    /// la rama aparece otro nuevo, se cuenta dos veces hasta el próximo análisis
    /// completo. Un borrado nunca produce ese caso.
    pub(crate) fn vaciar(&mut self, i: Indice, e: &Entrada) {
        let mut pendientes = vec![i];
        while let Some(p) = pendientes.pop() {
            let c = self.nodos[p as usize].carpeta;
            if c == NADA {
                continue;
            }
            let c = self.carpetas[c as usize];
            for h in c.primero..c.primero + c.cuantos {
                self.nodos[h as usize].marcas |= marca::MUERTO;
                pendientes.push(h);
            }
        }
        let relevos = self.relevos();
        let c = self.nodos[i as usize].carpeta as usize;
        let viejo = self.carpetas[c].total;
        self.propagar(i, |t| {
            t.logico -= viejo.logico;
            t.en_disco = t.en_disco - viejo.en_disco + e.en_disco;
            t.archivos -= viejo.archivos;
            t.carpetas -= viejo.carpetas;
        });
        self.carpetas[c].primero = 0;
        self.carpetas[c].cuantos = 0;
        self.carpetas[c].muertos = 0;
        let n = &mut self.nodos[i as usize];
        n.en_disco = e.en_disco;
        n.modificado = e.modificado;
        n.marcas &= !marca::INCOMPLETA;
        self.relevar(relevos);
    }

    /// Quita elementos que ya no están en el disco, sin volver a leer nada.
    /// Devuelve los nodos que ha quitado con cada uno, por si vuelven.
    /// Después hay que llamar a `cerrar`.
    pub(crate) fn quitar(&mut self, fuera: &[Indice]) -> Vec<Vec<Indice>> {
        let mut r = Vec::with_capacity(fuera.len());
        for &i in fuera {
            let mut quitados = Vec::new();
            if let Some(padre) = self.padre(i).filter(|_| !self.muerto(i)) {
                let mut pendientes = vec![i];
                while let Some(p) = pendientes.pop() {
                    if self.muerto(p) {
                        continue;
                    }
                    quitados.push(p);
                    self.nodos[p as usize].marcas |= marca::MUERTO;
                    if let Some(c) = self.carpetas.get(self.nodos[p as usize].carpeta as usize) {
                        pendientes.extend(c.primero..c.primero + c.cuantos);
                    }
                }
                self.sumar_rama(i, padre, false);
            }
            r.push(quitados);
        }
        let relevos = self.relevos();
        self.relevar(relevos);
        r
    }

    /// Devuelve al árbol lo que [`Self::quitar`] quitó. `false` si no se puede
    /// hacer sin leer el disco. Después hay que llamar a `cerrar`.
    pub(crate) fn revivir(&mut self, quitados: &[Indice]) -> bool {
        let Some(&i) = quitados.first() else {
            return false;
        };
        // Si su carpeta se ha vuelto a leer, estos nodos ya no son suyos.
        let padre = self.padre(i).filter(|p| {
            let c = self.carpetas[self.nodos[*p as usize].carpeta as usize];
            !self.muerto(*p) && (c.primero..c.primero + c.cuantos).contains(&i)
        });
        // Con varios nombres, ahora puede contar otro: hay que releer.
        let varios = marca::ENLACE_DURO | marca::REPETIDO;
        let posible = quitados
            .iter()
            .all(|n| self.muerto(*n) && self.nodos[*n as usize].marcas & varios == 0);
        let Some(padre) = padre.filter(|_| posible) else {
            return false;
        };
        for n in quitados {
            self.nodos[*n as usize].marcas &= !marca::MUERTO;
        }
        self.sumar_rama(i, padre, true);
        true
    }

    fn sumar_rama(&mut self, i: Indice, padre: Indice, mas: bool) {
        let t = self.ver(i).total;
        let es_carpeta = u64::from(self.nodos[i as usize].carpeta != NADA);
        let f = |a: &mut u64, b: u64| *a = if mas { *a + b } else { *a - b };
        self.propagar(padre, |s| {
            f(&mut s.logico, t.logico);
            f(&mut s.en_disco, t.en_disco);
            f(&mut s.archivos, t.archivos);
            f(&mut s.carpetas, t.carpetas + es_carpeta);
        });
        let c = self.nodos[padre as usize].carpeta as usize;
        let m = &mut self.carpetas[c].muertos;
        *m = if mas { *m - 1 } else { *m + 1 };
    }

    /// Si el nombre que contaba ha muerto, ahora cuenta otro de fuera.
    fn relevos(&self) -> Vec<(u32, u32)> {
        let mut relevos = Vec::new();
        for g in self.grupos.values() {
            let Some(antes) = g
                .nodos
                .iter()
                .find(|n| self.nodos[**n as usize].marcas & marca::REPETIDO == 0)
            else {
                continue;
            };
            if self.muerto(*antes)
                && let Some(nuevo) = g.nodos.iter().find(|n| !self.muerto(**n))
            {
                relevos.push((*antes, *nuevo));
            }
        }
        relevos
    }

    fn relevar(&mut self, relevos: Vec<(u32, u32)>) {
        for (antes, nuevo) in relevos {
            let a = self.nodos[antes as usize];
            let n = &mut self.nodos[nuevo as usize];
            n.logico = a.logico;
            n.en_disco = a.en_disco;
            n.marcas &= !marca::REPETIDO;
            let p = n.padre;
            self.propagar(p, |t| {
                t.logico += a.logico;
                t.en_disco += a.en_disco;
            });
        }
        let nodos = &self.nodos;
        self.grupos.retain(|_, g| {
            let antes = g.nodos.len();
            g.nodos
                .retain(|n| nodos[*n as usize].marcas & marca::MUERTO == 0);
            if g.nodos.len() != antes {
                // Puede haberse borrado algún nombre: se vuelve a preguntar.
                g.enlaces = None;
            }
            !g.nodos.is_empty()
        });
    }

    /// Consulta un nodo.
    #[must_use]
    pub fn ver(&self, i: Indice) -> Vista<'_> {
        let n = &self.nodos[i as usize];
        let total = if n.carpeta == NADA {
            Totales {
                logico: n.logico,
                en_disco: n.en_disco,
                archivos: 1,
                carpetas: 0,
                recuperable: if n.marcas & marca::ENLACE_DURO == 0 {
                    n.en_disco
                } else {
                    0
                },
            }
        } else {
            self.carpetas[n.carpeta as usize].total
        };
        Vista {
            indice: i,
            nombre: self.nombre(i),
            marcas: n.marcas,
            total,
            modificado: n.modificado,
        }
    }

    /// Carpeta que lo contiene; la raíz no tiene.
    #[must_use]
    pub fn padre(&self, i: Indice) -> Option<Indice> {
        Some(self.nodos[i as usize].padre).filter(|p| *p != NADA)
    }

    /// `false` si un análisis posterior lo sustituyó.
    #[must_use]
    pub fn vivo(&self, i: Indice) -> bool {
        !self.muerto(i)
    }

    /// Cuántos elementos contiene directamente.
    #[must_use]
    pub fn cuantos(&self, i: Indice) -> u32 {
        let c = self.nodos[i as usize].carpeta;
        if c == NADA {
            0
        } else {
            let c = &self.carpetas[c as usize];
            c.cuantos - c.muertos
        }
    }

    /// Contenido directo de una carpeta, sin ordenar.
    pub fn hijos(&self, i: Indice) -> impl Iterator<Item = Vista<'_>> {
        let c = self.nodos[i as usize].carpeta;
        let r = if c == NADA {
            0..0
        } else {
            let c = self.carpetas[c as usize];
            c.primero..c.primero + c.cuantos
        };
        r.filter(|h| !self.muerto(*h)).map(|h| self.ver(h))
    }

    /// Busca una ruta absoluta dentro del árbol.
    #[must_use]
    pub fn buscar(&self, ruta: &Path) -> Option<Indice> {
        let resto = ruta.strip_prefix(&self.raiz).ok()?;
        let mut i = RAIZ;
        for parte in resto.components() {
            i = self
                .hijos(i)
                .find(|h| *h.nombre == *parte.as_os_str())?
                .indice;
        }
        Some(i)
    }

    /// Memoria reservada, en bytes.
    #[must_use]
    pub fn memoria(&self) -> usize {
        self.nodos.capacity() * size_of::<Nodo>()
            + self.carpetas.capacity() * size_of::<Carpeta>()
            + self.letras.capacity()
            + self.nombres.capacity() * 9
            + self.grupos.capacity() * (size_of::<Identidad>() + size_of::<Grupo>() + 8)
    }
}
