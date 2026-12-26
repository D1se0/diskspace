use crate::consulta::Peticion;
use crate::esquema::{Accion, Catalogo, Regla, Texto};
use crate::proteccion::{self, Motivo};
use crate::{Clasificacion, Contexto, Unidad, tipos};
use diskspace_core::{
    Busqueda, Capa, Categoria, Consulta, EstadoEvidencia as E, Evidencia, Ficha, Orden,
    OrigenFecha, Pagina, Textos, TipoEvidencia as T, Veredicto, Zona, ZonaVista, decidir,
    nombre_visible, ruta_visible,
};
use diskspace_scan::{Arbol, Indice, Vista, marca};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;

/// A partir de aquí, un identificador señala un nodo real del árbol.
pub(crate) const REALES: u32 = 1 << 24;
/// Un identificador depende solo de lo que nombra: sigue valiendo, o deja de
/// existir, cuando se retira otra cosa. Hasta aquí, zonas y grupos; después,
/// los nodos del disco; desde `UNIDADES`, los que tienen fila propia.
const UNIDADES: u32 = 1 << 31;
const GRUPOS: u32 = 100;

/// El nodo que nombra un identificador sin fila propia.
fn real(id: u32) -> Option<Indice> {
    (REALES..UNIDADES).contains(&id).then(|| id - REALES)
}
const DIA: i64 = 86_400;

/// Lo que se pregunta fuera del árbol sobre una unidad.
#[derive(Debug)]
pub struct Consultado<'a> {
    /// Árbol analizado.
    pub arbol: &'a Arbol,
    /// Dónde empieza.
    pub nodo: Indice,
    /// Ruta real.
    pub ruta: PathBuf,
    /// Regla que la reconoció.
    pub regla: Option<&'a Regla>,
}

/// Un punto concreto del que depende algo de fuera.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Senal {
    /// Qué se menciona.
    pub ruta: PathBuf,
    /// También se depende de lo que contiene.
    pub hereda: bool,
}

/// Busca evidencias en el sistema: procesos, paquetes, servicios.
pub trait Comprobador {
    /// Evidencias externas de una unidad.
    fn comprobar(&self, u: &Consultado<'_>) -> Vec<Evidencia>;
    /// De qué partes de la unidad dependen otros. `None` si no se sabe: entonces
    /// se da por mencionada entera.
    fn localizar(&self, _u: &Consultado<'_>) -> Option<Vec<Senal>> {
        None
    }
    /// Evidencias que solo se buscan al abrir una ficha.
    fn detallar(&self, _u: &Consultado<'_>) -> Vec<Evidencia> {
        Vec::new()
    }
}

/// Para resultados provisionales: nada se da por comprobado.
#[derive(Debug, Clone, Copy)]
pub struct SinComprobar;

impl Comprobador for SinComprobar {
    fn comprobar(&self, _: &Consultado<'_>) -> Vec<Evidencia> {
        vec![Evidencia::nueva(T::Abierto, E::NoComprobable)]
    }
}

type ClaveLista = (u32, Orden, bool, Option<Veredicto>);

#[derive(Debug)]
pub(crate) struct Fila {
    pub capa: Capa,
    pub hijos: Hijos,
}

#[derive(Debug)]
pub(crate) enum Hijos {
    /// Contenido real de una unidad.
    Unidad(usize),
    /// Varias capas juntas.
    Capas(Vec<u32>),
}

/// Capas, veredictos y fichas de un análisis.
#[derive(Debug)]
pub struct Modelo {
    pub(crate) clas: Clasificacion,
    evidencias: Vec<Vec<Evidencia>>,
    /// Por qué está protegido el sitio de cada unidad, si lo está.
    motivos: Vec<Option<Motivo>>,
    /// Veredicto de cada unidad sin contar lo protegido que contenga.
    propios: Vec<Veredicto>,
    /// El veredicto de lo que nadie menciona, si se sabe qué se menciona.
    apartes: Vec<Option<Veredicto>>,
    /// Lo mencionado y las carpetas que lo contienen, dentro de su unidad.
    senalados: HashSet<Indice>,
    /// Lo mencionado con todo lo que contiene.
    heredan: HashSet<Indice>,
    /// Lo que la persona ha desbloqueado.
    liberados: HashSet<Indice>,
    /// El más prudente de lo que otras unidades recortan dentro de una carpeta.
    recortes: HashMap<Indice, Veredicto>,
    /// Carpetas con algo dentro que no se pudo leer.
    incompletas: HashSet<Indice>,
    /// Una fila por unidad, en el mismo orden; después, los grupos y las zonas.
    pub(crate) filas: Vec<Fila>,
    /// Fila de cada identificador.
    indice: HashMap<u32, usize>,
    zonas: Vec<u32>,
    maximo: bool,
    /// Momento del análisis, en segundos.
    pub(crate) ahora: i64,
    /// Lo que la persona ha pedido no sugerir…
    pub(crate) ignorados: HashSet<Indice>,
    /// …y las carpetas que lo contienen.
    pub(crate) sobre_ignorados: HashSet<Indice>,
    /// Última búsqueda, por lo mismo que `ultima`.
    pub(crate) hallado: Option<(Busqueda, Peticion, Vec<Indice>)>,
    /// Última lista ordenada: la interfaz la pide por páginas.
    ultima: Option<(ClaveLista, Vec<u32>)>,
}

/// Lo que decide una regla mirando solo el árbol.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Hechos {
    /// Segundos desde el último cambio.
    pub quieto: Option<i64>,
    /// Segundos desde el último cambio del resto del proyecto.
    pub proyecto: Option<i64>,
    /// Hay archivo de bloqueo de versiones.
    pub lockfile: bool,
    pub nube: bool,
}

pub(crate) fn internas(r: Option<&Regla>, h: Hechos) -> Vec<Evidencia> {
    let mut v = Vec::new();
    if let Some(r) = r {
        let b = &r.blockers;
        if let (Some(m), Some(q)) = (b.modified_within_minutes, h.quieto) {
            let hace_poco = q < i64::from(m) * 60;
            v.push(if hace_poco {
                Evidencia::nueva(T::Antiguedad, E::EnContra).con(
                    format!("Algo escribió aquí hace menos de {}.", plazo(m, true)),
                    format!("Something wrote here less than {} ago.", plazo(m, false)),
                )
            } else {
                Evidencia::nueva(T::Antiguedad, E::AFavor).con(
                    "Según la fecha de modificación.",
                    "Based on the modification date.",
                )
            });
        }
        if let (Some(d), Some(p)) = (b.active_days, h.proyecto) {
            let activo = p < i64::from(d) * DIA;
            v.push(
                Evidencia::nueva(
                    T::ProyectoActivo,
                    if activo { E::EnContra } else { E::AFavor },
                )
                .con(
                    format!(
                        "Último cambio en el resto del proyecto: hace {} días.",
                        p.max(0) / DIA
                    ),
                    format!(
                        "Last change in the rest of the project: {} days ago.",
                        p.max(0) / DIA
                    ),
                ),
            );
        }
        if !b.lockfiles.is_empty() {
            let l = b.lockfiles.join(", ");
            v.push(if h.lockfile {
                Evidencia::nueva(T::Regenerable, E::AFavor).con(
                    "Hay una lista exacta de versiones.",
                    "There is an exact list of versions.",
                )
            } else {
                Evidencia::nueva(T::Regenerable, E::EnContra).con(
                    format!("Falta la lista exacta de versiones ({l})."),
                    format!("The exact list of versions is missing ({l})."),
                )
            });
        } else if r.base_verdict <= Veredicto::Regenerable {
            v.push(Evidencia::nueva(T::Regenerable, E::AFavor));
        }
        if !r.verified {
            v.push(Evidencia::nueva(T::Propietario, E::NoComprobable).con(
                "La documentación oficial no confirma esta ubicación.",
                "The official documentation does not confirm this location.",
            ));
        }
    }
    if h.nube {
        v.push(Evidencia::nueva(T::Nube, E::EnContra).con(
            "Borrarlo aquí puede borrarlo también en la nube y en tus otros dispositivos.",
            "Deleting it here may also delete it in the cloud and on your other devices.",
        ));
    }
    v
}

fn plazo(m: u32, es: bool) -> String {
    match (m, es) {
        (1440, true) => "un día".into(),
        (1440, false) => "one day".into(),
        (m, true) => format!("{m} minutos"),
        (m, false) => format!("{m} minutes"),
    }
}

impl Modelo {
    /// Construye las capas. `ahora` en segundos desde 1970; `maximo` si lo
    /// recuperable no se puede saber con exactitud.
    #[must_use]
    pub fn nuevo(
        a: &Arbol,
        c: &Contexto,
        catalogo: &Catalogo,
        comprobador: &dyn Comprobador,
        ahora: i64,
        maximo: bool,
    ) -> Self {
        Self::con_liberados(a, c, catalogo, comprobador, ahora, maximo, &[])
    }

    /// Como [`Self::nuevo`], con partes en las que la persona ha quitado el bloqueo
    /// por uso o dependencias. Pasan a «Decide tú»; lo abierto y lo protegido no.
    #[must_use]
    pub fn con_liberados(
        a: &Arbol,
        c: &Contexto,
        catalogo: &Catalogo,
        comprobador: &dyn Comprobador,
        ahora: i64,
        maximo: bool,
        liberados: &[Indice],
    ) -> Self {
        let clas = Clasificacion::nueva(a, c, catalogo);
        let mut m = Self {
            evidencias: Vec::with_capacity(clas.unidades.len()),
            propios: Vec::new(),
            apartes: Vec::new(),
            senalados: HashSet::new(),
            heredan: HashSet::new(),
            liberados: liberados.iter().copied().collect(),
            motivos: Vec::new(),
            recortes: HashMap::new(),
            incompletas: incompletas(a),
            filas: Vec::new(),
            indice: HashMap::new(),
            zonas: Vec::new(),
            maximo,
            ahora,
            ultima: None,
            ignorados: HashSet::new(),
            sobre_ignorados: HashSet::new(),
            hallado: None,
            clas,
        };
        let mut veredictos = Vec::with_capacity(m.clas.unidades.len());
        for k in 0..m.clas.unidades.len() {
            let u = &m.clas.unidades[k];
            let regla = u.regla.map(|r| &catalogo.reglas[r]);
            let (ev, propio) = m.evaluar(a, c, u, regla, comprobador);
            let base = regla.map(|r| r.base_verdict);
            let (aparte, senales) = if localizable(regla.is_some(), u, &ev) {
                let resto: Vec<Evidencia> = ev
                    .iter()
                    .filter(|e| {
                        !(externa(e.tipo) && e.estado == E::EnContra) && e.tipo != T::Proteccion
                    })
                    .cloned()
                    .collect();
                let s = comprobador.localizar(&Consultado {
                    arbol: a,
                    nodo: u.nodo,
                    ruta: a.ruta(u.nodo),
                    regla,
                });
                (s.is_some().then(|| decidir(base, &resto)), s)
            } else {
                (None, None)
            };
            let libre = |v: Veredicto| {
                if v == Veredicto::EnUso && !abierta(&ev) && m.liberado(a, u.nodo) {
                    Veredicto::DecideTu
                } else {
                    v
                }
            };
            veredictos.push(libre(decidir(base, &ev)));
            let propio = libre(propio);
            let raiz = u.nodo;
            m.senalar(a, raiz, senales.unwrap_or_default());
            let u = &m.clas.unidades[k];
            m.evidencias.push(ev);
            m.propios.push(propio);
            m.apartes.push(aparte);
            m.motivos
                .push(proteccion::protegida(&c.de_nodo(a, u.nodo), c));
        }
        // Una unidad contenida va siempre después de su contenedor.
        for k in (0..veredictos.len()).rev() {
            let Some(fuera) = m.clas.unidades[k].dentro_de else {
                continue;
            };
            let v = veredictos[k];
            veredictos[fuera] = veredictos[fuera].max(v);
            let raiz = m.clas.unidades[fuera].nodo;
            let mut i = a.padre(m.clas.unidades[k].nodo);
            while let Some(j) = i.filter(|j| *j != raiz) {
                let r = m.recortes.entry(j).or_insert(v);
                *r = (*r).max(v);
                i = a.padre(j);
            }
        }
        m.montar(a, catalogo, &veredictos);
        m
    }

    fn evaluar(
        &self,
        a: &Arbol,
        c: &Contexto,
        u: &Unidad,
        regla: Option<&Regla>,
        comp: &dyn Comprobador,
    ) -> (Vec<Evidencia>, Veredicto) {
        let base = regla.map(|r| r.base_verdict);
        let partes = c.de_nodo(a, u.nodo);
        let motivo = proteccion::protegida(&partes, c);
        if motivo.is_some() || base == Some(Veredicto::Protegido) {
            let t = motivo.map_or_else(
                || Textos {
                    es: "Hay que retirarlo con su propio programa.".into(),
                    en: "It has to be removed with its own program.".into(),
                },
                Motivo::textos,
            );
            return (
                vec![Evidencia {
                    tipo: T::Proteccion,
                    estado: E::EnContra,
                    detalle: Some(t),
                }],
                Veredicto::Protegido,
            );
        }
        let padre = a.padre(u.nodo);
        let desde = |f: u32| (f > 0).then(|| self.ahora - i64::from(f));
        let hechos = Hechos {
            quieto: desde(u.fecha),
            proyecto: padre.and_then(|p| desde(self.clas.fecha(p))),
            lockfile: regla.is_some_and(|r| {
                padre.is_some_and(|p| {
                    a.hijos(p).any(|h| {
                        r.blockers
                            .lockfiles
                            .iter()
                            .any(|l| h.nombre.eq_ignore_ascii_case(l))
                    })
                })
            }),
            nube: self.clas.nube.contains(&u.nodo) || c.nubes.iter().any(|n| partes.starts_with(n)),
        };
        let mut ev = internas(regla, hechos);
        ev.extend(comp.comprobar(&Consultado {
            arbol: a,
            nodo: u.nodo,
            ruta: a.ruta(u.nodo),
            regla,
        }));
        let propio = decidir(base, &ev);
        ev.insert(0, self.proteccion_de(a, u.nodo));
        (ev, propio)
    }

    fn senalar(&mut self, a: &Arbol, raiz: Indice, senales: Vec<Senal>) {
        for s in senales {
            // Lo que no salió en el análisis se apunta en la carpeta que lo tendría.
            let Some(i) = s.ruta.ancestors().find_map(|r| a.buscar(r)) else {
                continue;
            };
            let dentro = std::iter::successors(Some(i), |j| a.padre(*j)).any(|j| j == raiz);
            // Quien contiene a la unidad la contiene entera.
            let i = if dentro { i } else { raiz };
            if s.hereda {
                self.heredan.insert(i);
            }
            let mut j = Some(i);
            while let Some(k) = j {
                self.senalados.insert(k);
                j = a.padre(k).filter(|_| k != raiz);
            }
        }
    }

    /// ¿Depende alguien de esto, o de una carpeta de su unidad que lo contiene?
    fn hereda(&self, a: &Arbol, i: Indice, raiz: Indice) -> bool {
        let mut j = Some(i);
        while let Some(k) = j {
            if self.heredan.contains(&k) {
                return true;
            }
            j = a.padre(k).filter(|_| k != raiz);
        }
        false
    }

    fn liberado(&self, a: &Arbol, i: Indice) -> bool {
        !self.liberados.is_empty()
            && std::iter::successors(Some(i), |j| a.padre(*j)).any(|j| self.liberados.contains(&j))
    }

    /// ¿Hay algo protegido dentro?
    fn proteccion_de(&self, a: &Arbol, i: Indice) -> Evidencia {
        match self.clas.protegido.get(&i) {
            None if self.incompletas.contains(&i) => {
                Evidencia::nueva(T::Proteccion, E::NoComprobable).con(
                    "No he podido leer todo lo que contiene.",
                    "I could not read everything inside.",
                )
            }
            None => Evidencia::nueva(T::Proteccion, E::AFavor),
            Some((donde, motivo)) => {
                let t = motivo.textos();
                let r = ruta_visible(&a.ruta(*donde));
                Evidencia::nueva(T::Proteccion, E::EnContra).con(
                    format!("Contiene algo protegido: {r}. {}", t.es),
                    format!("It holds something protected: {r}. {}", t.en),
                )
            }
        }
    }

    fn anotar(&mut self, f: Fila) {
        self.indice.insert(f.capa.id, self.filas.len());
        self.filas.push(f);
    }

    fn fila(&self, id: u32) -> Option<&Fila> {
        self.indice.get(&id).map(|i| &self.filas[*i])
    }

    fn montar(&mut self, a: &Arbol, catalogo: &Catalogo, veredictos: &[Veredicto]) {
        let mut grupos: BTreeMap<(usize, Veredicto), Vec<u32>> = BTreeMap::new();
        for (k, u) in self.clas.unidades.iter().enumerate() {
            let regla = u.regla.map(|r| &catalogo.reglas[r]);
            let categoria = regla.map_or_else(|| sin_regla(a, u), |r| r.category);
            let zona = match regla {
                Some(r) => r.zone.unwrap_or_else(|| tipos::zona(categoria)),
                None if self.motivos[k] == Some(Motivo::Sistema) => Zona::Sistema,
                None => tipos::zona(categoria),
            };
            let nodo = a.ver(u.nodo);
            let nombre = match regla {
                Some(r) => rellenar(r, catalogo, &nombre_visible(&nodo.nombre), |t| &t.name),
                None => iguales(nombre_visible(&nodo.nombre)),
            };
            let recortados = self.clas.restado.get(&u.nodo).map_or(0, |r| r.1);
            let id = UNIDADES + u.nodo;
            self.indice.insert(id, self.filas.len());
            self.filas.push(Fila {
                capa: Capa {
                    id,
                    padre: None,
                    zona,
                    nombre,
                    categoria,
                    veredicto: veredictos[k],
                    en_disco: u.total.en_disco,
                    logico: u.total.logico,
                    recuperable: u.total.recuperable,
                    recuperable_es_maximo: self.maximo,
                    elementos: corto(u.total.archivos),
                    fecha: self.fecha(u.fecha, nodo.modificado),
                    origen_fecha: OrigenFecha::Modificacion,
                    sin_comprobar: self.evidencias[k]
                        .iter()
                        .any(|e| e.estado == E::NoComprobable),
                    hijos: a.cuantos(u.nodo).saturating_sub(recortados),
                    ignorada: false,
                },
                hijos: Hijos::Unidad(k),
            });
            if let Some(i) = u
                .regla
                .filter(|i| !catalogo.reglas[*i].app.contains("{nombre}"))
            {
                grupos.entry((i, veredictos[k])).or_default().push(id);
            }
        }
        grupos.retain(|_, g| g.len() > 1);
        for ((i, v), miembros) in grupos {
            let id = GRUPOS + corto(i as u64) * 8 + v as u32;
            self.agrupar(a, catalogo, (id, &catalogo.reglas[i]), v, miembros);
        }
        // Un testigo por zona, con todo lo que no está ya en un grupo.
        let mut zonas: BTreeMap<u8, (Zona, Vec<u32>)> = BTreeMap::new();
        for f in &self.filas {
            if f.capa.padre.is_none() && (f.capa.elementos > 0 || f.capa.en_disco > 0) {
                zonas
                    .entry(f.capa.zona as u8)
                    .or_insert((f.capa.zona, Vec::new()))
                    .1
                    .push(f.capa.id);
            }
        }
        for (zona, hijos) in zonas.into_values() {
            let id = 1 + zona as u32;
            let mut capa = self.sumar(id, &hijos);
            capa.zona = zona;
            capa.categoria = Categoria::Desconocido;
            for h in &hijos {
                self.filas[self.indice[h]].capa.padre = Some(id);
            }
            self.zonas.push(id);
            self.anotar(Fila {
                capa,
                hijos: Hijos::Capas(hijos),
            });
        }
    }

    fn agrupar(
        &mut self,
        a: &Arbol,
        catalogo: &Catalogo,
        (id, r): (u32, &Regla),
        v: Veredicto,
        miembros: Vec<u32>,
    ) {
        let mut capa = self.sumar(id, &miembros);
        let n = miembros.len().to_string();
        let t = rellenar(r, catalogo, "", |t| t.group.as_ref().unwrap_or(&t.name));
        capa.nombre = Textos {
            es: t.es.replace("{n}", &n),
            en: t.en.replace("{n}", &n),
        };
        capa.veredicto = v;
        for m in &miembros {
            let f = &mut self.filas[self.indice[m]];
            f.capa.padre = Some(id);
            let Hijos::Unidad(k) = f.hijos else { continue };
            let nodo = self.clas.unidades[k].nodo;
            let propio = nombre_visible(&a.nombre(nodo));
            // Un proyecto se reconoce por su carpeta, no por «target».
            let nombre = match a.padre(nodo).filter(|_| r.r#match.extensions.is_empty()) {
                None => propio,
                Some(p) => {
                    let madre = ruta_visible(std::path::Path::new(&*a.nombre(p)));
                    let madre = madre
                        .rsplit(['/', '\\'])
                        .find(|s| !s.is_empty())
                        .unwrap_or_default()
                        .to_owned();
                    if r.r#match.dir_name.is_some() || r.r#match.any_dir {
                        madre
                    } else {
                        format!("{madre}/{propio}")
                    }
                }
            };
            f.capa.nombre = iguales(nombre);
        }
        self.anotar(Fila {
            capa,
            hijos: Hijos::Capas(miembros),
        });
    }

    /// Una capa que reúne a otras: suma tamaños y se queda con lo más prudente.
    fn sumar(&self, id: u32, ids: &[u32]) -> Capa {
        let mut s = self.filas[self.indice[&ids[0]]].capa.clone();
        for i in &ids[1..] {
            let x = &self.filas[self.indice[i]].capa;
            s.en_disco += x.en_disco;
            s.logico += x.logico;
            s.recuperable += x.recuperable;
            s.elementos = s.elementos.saturating_add(x.elementos);
            s.fecha = s.fecha.max(x.fecha);
            s.veredicto = s.veredicto.max(x.veredicto);
            s.sin_comprobar |= x.sin_comprobar;
        }
        Capa {
            id,
            padre: None,
            hijos: corto(ids.len() as u64),
            nombre: Textos {
                es: String::new(),
                en: String::new(),
            },
            ..s
        }
    }

    pub(crate) fn fecha(&self, contenido: u32, propia: i64) -> i64 {
        let s = if contenido > 0 {
            contenido.into()
        } else {
            propia
        };
        // Un reloj mal puesto no debe crear capas «del futuro».
        s.clamp(0, self.ahora) * 1000
    }

    fn capa_real(&self, a: &Arbol, c: &Contexto, i: Indice, padre: u32) -> Option<Capa> {
        let k = self.clas.unidad_de(i)?;
        let unidad = &self.filas[k].capa;
        let v: Vista<'_> = a.ver(i);
        let t = self.clas.neto(a, i);
        let carpeta = v.es(marca::CARPETA);
        let raiz = self.clas.unidades[k].nodo;
        let mut veredicto = match self.apartes[k] {
            Some(v) if !self.senalados.contains(&i) && !self.hereda(a, i, raiz) => v,
            _ => self.propios[k],
        };
        if veredicto == Veredicto::EnUso && !abierta(&self.evidencias[k]) && self.liberado(a, i) {
            veredicto = Veredicto::DecideTu;
        }
        if self.clas.protegido.contains_key(&i)
            || proteccion::protegida(&c.de_nodo(a, i), c).is_some()
        {
            veredicto = Veredicto::Protegido;
        }
        // Lo que no se ha leído podría contener algo protegido.
        if self.incompletas.contains(&i) {
            veredicto = Veredicto::Protegido;
        }
        if let Some(r) = self.recortes.get(&i) {
            veredicto = veredicto.max(*r);
        }
        let suelto = self.clas.unidades[k].contenedor && !carpeta;
        let categoria = if suelto {
            tipos::por_extension(&v.nombre.to_string_lossy()).unwrap_or(unidad.categoria)
        } else {
            unidad.categoria
        };
        let recortados = self.clas.restado.get(&i).map_or(0, |r| r.1);
        Some(Capa {
            id: REALES + i,
            padre: Some(padre),
            zona: unidad.zona,
            nombre: iguales(nombre_visible(&v.nombre)),
            categoria,
            veredicto,
            en_disco: t.en_disco,
            logico: t.logico,
            recuperable: t.recuperable,
            recuperable_es_maximo: self.maximo || v.es(marca::ENLACE_DURO),
            elementos: corto(t.archivos),
            fecha: self.fecha(self.clas.fecha(i), v.modificado),
            origen_fecha: OrigenFecha::Modificacion,
            sin_comprobar: self.incompletas.contains(&i),
            hijos: a.cuantos(i).saturating_sub(recortados),
            ignorada: self.ignorado(a, i),
        })
    }

    /// Nodo del árbol que muestra una capa; un grupo no tiene uno solo.
    #[must_use]
    pub fn nodo(&self, id: u32) -> Option<Indice> {
        if let Some(i) = real(id) {
            return Some(i);
        }
        match self.fila(id)?.hijos {
            Hijos::Unidad(k) => Some(self.clas.unidades[k].nodo),
            Hijos::Capas(_) => None,
        }
    }

    /// Todos los nodos que muestra una capa; de una zona, ninguno.
    #[must_use]
    pub fn nodos(&self, id: u32) -> Vec<Indice> {
        match self.fila(id).map(|f| &f.hijos) {
            Some(Hijos::Capas(v)) if id >= GRUPOS => {
                v.iter().filter_map(|i| self.nodo(*i)).collect()
            }
            _ => self.nodo(id).into_iter().collect(),
        }
    }

    /// Las capas con significado propio, sin agrupar.
    pub fn unidades(&self) -> impl Iterator<Item = (&Capa, Indice, Option<usize>)> {
        self.clas
            .unidades
            .iter()
            .zip(&self.filas)
            .map(|(u, f)| (&f.capa, u.nodo, u.regla))
    }

    /// Una capa por su identificador.
    #[must_use]
    pub fn capa(&self, a: &Arbol, c: &Contexto, id: u32) -> Option<Capa> {
        let Some(i) = real(id) else {
            return self.fila(id).map(|f| f.capa.clone());
        };
        if i as usize >= a.len() || !a.vivo(i) {
            return None;
        }
        let k = self.clas.unidad_de(i)?;
        let padre = a.padre(i)?;
        // Los hijos directos de una unidad cuelgan de su capa, no de su nodo.
        let padre = if self.clas.unidades[k].nodo == padre {
            self.filas[k].capa.id
        } else {
            REALES + padre
        };
        self.capa_real(a, c, i, padre)
    }

    fn ids_hijos(&self, a: &Arbol, id: u32) -> Vec<u32> {
        let nodo = |i: Indice, k: usize| -> Vec<u32> {
            a.hijos(i)
                .map(|h| h.indice)
                .filter(|h| self.clas.unidad_de(*h) == Some(k))
                .map(|h| REALES + h)
                .collect()
        };
        if id == 0 {
            return self
                .zonas
                .iter()
                .flat_map(|z| self.ids_hijos(a, *z))
                .collect();
        }
        if let Some(i) = real(id) {
            return if (i as usize) < a.len() && a.vivo(i) {
                self.clas.unidad_de(i).map_or_else(Vec::new, |k| nodo(i, k))
            } else {
                Vec::new()
            };
        }
        match self.fila(id).map(|f| &f.hijos) {
            Some(Hijos::Unidad(k)) => nodo(self.clas.unidades[*k].nodo, *k),
            Some(Hijos::Capas(v)) => v.clone(),
            None => Vec::new(),
        }
    }

    /// Qué se retiraría exactamente al elegir estas capas: la lista de lo que
    /// hay que mover, cada cosa entera. Lo que otra capa muestra aparte no va
    /// incluido, y las carpetas que deben seguir existiendo se vacían por
    /// dentro. `None` si salen más de `maximo`.
    #[must_use]
    pub fn objetivos(
        &self,
        a: &Arbol,
        c: &Contexto,
        ids: &[u32],
        maximo: usize,
    ) -> Option<Vec<u32>> {
        let mut r = Vec::new();
        let mut vistos = HashSet::new();
        let mut pendientes: Vec<u32> = ids.iter().rev().copied().collect();
        while let Some(id) = pendientes.pop() {
            if id == 0 || !vistos.insert(id) {
                continue;
            }
            let nodo = if let Some(i) = real(id) {
                Some(i).filter(|i| (*i as usize) < a.len() && a.vivo(*i))
            } else {
                match self.fila(id).map(|f| &f.hijos) {
                    Some(Hijos::Unidad(k)) => Some(self.clas.unidades[*k].nodo),
                    Some(Hijos::Capas(v)) => {
                        // Lo ignorado solo va si se elige por sí mismo.
                        let va = |i: &&u32| self.fila(**i).is_some_and(|f| !f.capa.ignorada);
                        pendientes.extend(v.iter().filter(va).rev());
                        None
                    }
                    None => None,
                }
            };
            let Some(i) = nodo else { continue };
            if a.ver(i).es(marca::CARPETA) && self.se_queda(a, c, i, id) {
                pendientes.extend(self.ids_hijos(a, id).iter().rev());
            } else {
                r.push(id);
                if r.len() > maximo {
                    return None;
                }
            }
        }
        Some(r)
    }

    /// Una carpeta que no se puede mover entera: contiene algo que se muestra
    /// aparte, o el sistema cuenta con que exista.
    fn se_queda(&self, a: &Arbol, c: &Contexto, i: Indice, id: u32) -> bool {
        if self.clas.restado.contains_key(&i) {
            return true;
        }
        let partes = c.de_nodo(a, i);
        c.variables.iter().any(|v| v.1 == partes)
            || c.nubes.contains(&partes)
            || self
                .fila(id)
                .is_some_and(|f| f.capa.categoria == Categoria::Temporales)
    }

    /// Una página del contenido de una capa. `id` 0 son todas las zonas.
    pub fn hijos(&mut self, a: &Arbol, c: &Contexto, id: u32, q: &Consulta) -> Pagina {
        let clave = (id, q.orden, q.desc, q.veredicto);
        if self.ultima.as_ref().is_none_or(|u| u.0 != clave) {
            let mut capas: Vec<Capa> = self
                .ids_hijos(a, id)
                .into_iter()
                .filter_map(|h| self.capa(a, c, h))
                .filter(|h| q.veredicto.is_none_or(|v| v == h.veredicto))
                .collect();
            capas.sort_by(|x, y| {
                let o = match q.orden {
                    Orden::EnDisco => x.en_disco.cmp(&y.en_disco),
                    Orden::Recuperable => x.recuperable.cmp(&y.recuperable),
                    Orden::Fecha => x.fecha.cmp(&y.fecha),
                    Orden::Elementos => x.elementos.cmp(&y.elementos),
                    Orden::Nombre => x.nombre.es.to_lowercase().cmp(&y.nombre.es.to_lowercase()),
                };
                if q.desc { o.reverse() } else { o }.then(x.id.cmp(&y.id))
            });
            self.ultima = Some((clave, capas.iter().map(|x| x.id).collect()));
        }
        let ids = self.ultima.as_ref().map_or(&[][..], |u| &u.1);
        let desde = (q.desde as usize).min(ids.len());
        let hasta = desde
            .saturating_add(q.cuantos.min(1000) as usize)
            .min(ids.len());
        Pagina {
            total: corto(ids.len() as u64),
            capas: ids[desde..hasta]
                .iter()
                .filter_map(|i| self.capa(a, c, *i))
                .collect(),
        }
    }

    /// Un testigo por zona.
    #[must_use]
    pub fn zonas(&self) -> Vec<Capa> {
        self.zonas
            .iter()
            .map(|z| self.filas[self.indice[z]].capa.clone())
            .collect()
    }

    /// Los testigos con sus capas mayores, para dibujar sin más preguntas.
    #[must_use]
    pub fn resumen(&self, cuantas: usize) -> Vec<ZonaVista> {
        self.zonas
            .iter()
            .map(|z| {
                let f = &self.filas[self.indice[z]];
                let Hijos::Capas(ids) = &f.hijos else {
                    return ZonaVista {
                        zona: f.capa.clone(),
                        mayores: Vec::new(),
                    };
                };
                let mut m: Vec<&Capa> = ids
                    .iter()
                    .map(|i| &self.filas[self.indice[i]].capa)
                    .collect();
                m.sort_by(|x, y| y.en_disco.cmp(&x.en_disco).then(x.id.cmp(&y.id)));
                ZonaVista {
                    zona: f.capa.clone(),
                    mayores: m.into_iter().take(cuantas).cloned().collect(),
                }
            })
            .collect()
    }

    /// Capas listas para retirar, al nivel más alto.
    #[must_use]
    pub fn propuesta(&self) -> Vec<Capa> {
        let sin_zona = |f: &&Fila| f.capa.padre.is_some_and(|p| self.zonas.contains(&p));
        let mut v: Vec<Capa> = self
            .filas
            .iter()
            .filter(sin_zona)
            .flat_map(|f| match &f.hijos {
                // De un grupo con algo ignorado se sugiere solo el resto.
                Hijos::Capas(v) if !v.iter().all(|i| self.sugerible(*i)) => v
                    .iter()
                    .filter(|i| self.sugerible(**i))
                    .filter_map(|i| self.fila(*i))
                    .map(|f| &f.capa)
                    .collect(),
                Hijos::Unidad(_) if !self.sugerible(f.capa.id) => Vec::new(),
                _ => vec![&f.capa],
            })
            .filter(|c| c.veredicto == Veredicto::Listo && c.recuperable > 0)
            .cloned()
            .collect();
        v.sort_by_key(|c| std::cmp::Reverse(c.recuperable));
        v
    }

    fn sugerible(&self, id: u32) -> bool {
        self.nodo(id)
            .is_some_and(|i| !self.sobre_ignorados.contains(&i))
            && self.fila(id).is_some_and(|f| !f.capa.ignorada)
    }

    /// Capa que muestra una ruta del árbol.
    #[must_use]
    pub fn de_nodo(&self, a: &Arbol, c: &Contexto, i: Indice) -> Option<Capa> {
        let k = self.clas.unidad_de(i)?;
        self.capa(
            a,
            c,
            if self.clas.unidades[k].nodo == i {
                self.filas[k].capa.id
            } else {
                REALES + i
            },
        )
    }

    /// Las cinco respuestas. `None` si el identificador no existe.
    #[must_use]
    pub fn ficha(
        &self,
        a: &Arbol,
        c: &Contexto,
        catalogo: &Catalogo,
        comp: &dyn Comprobador,
        id: u32,
    ) -> Option<Ficha> {
        let capa = self.capa(a, c, id)?;
        let (k, nodo) = if let Some(i) = real(id) {
            (self.clas.unidad_de(i)?, i)
        } else {
            match &self.fila(id)?.hijos {
                Hijos::Unidad(k) => (*k, self.clas.unidades[*k].nodo),
                Hijos::Capas(v) => match self.filas[self.indice[v.first()?]].hijos {
                    Hijos::Unidad(k) => (k, self.clas.unidades[k].nodo),
                    Hijos::Capas(_) => return None,
                },
            }
        };
        let grupo = matches!(self.fila(id).map(|f| &f.hijos), Some(Hijos::Capas(_)));
        let u = &self.clas.unidades[k];
        let regla = u.regla.map(|r| &catalogo.reglas[r]);
        let nombre = nombre_visible(&a.nombre(u.nodo));
        let mut evidencias = self.evidencias[k].clone();
        if grupo {
            evidencias = self.reunir(id);
        } else if nodo != u.nodo {
            // Lo protegido se mira en el elemento concreto, no en toda la unidad.
            if let Some(e) = evidencias.iter_mut().find(|e| e.tipo == T::Proteccion) {
                *e = match proteccion::protegida(&c.de_nodo(a, nodo), c) {
                    Some(m) => Evidencia {
                        tipo: T::Proteccion,
                        estado: E::EnContra,
                        detalle: Some(m.textos()),
                    },
                    None if regla.is_some_and(|r| r.base_verdict == Veredicto::Protegido) => {
                        e.clone()
                    }
                    None => self.proteccion_de(a, nodo),
                };
            }
            // Y quién lo menciona a él, si se sabe.
            if self.apartes[k].is_some() && !self.hereda(a, nodo, u.nodo) {
                evidencias.retain(|e| {
                    e.tipo != T::Referencia
                        && !(e.tipo == T::Propietario && e.estado == E::EnContra)
                });
                evidencias.extend(
                    comp.comprobar(&Consultado {
                        arbol: a,
                        nodo,
                        ruta: a.ruta(nodo),
                        regla: None,
                    })
                    .into_iter()
                    .filter(|e| externa(e.tipo)),
                );
            }
        }
        if !grupo {
            let regla = regla.filter(|_| nodo == u.nodo);
            for e in comp.detallar(&Consultado {
                arbol: a,
                nodo,
                ruta: a.ruta(nodo),
                regla,
            }) {
                // Una sola respuesta por comprobación: la más desfavorable.
                match evidencias.iter_mut().find(|x| x.tipo == e.tipo) {
                    None => evidencias.push(e),
                    Some(x) if gravedad(e.estado) >= gravedad(x.estado) => *x = e,
                    Some(_) => {}
                }
            }
        }
        // Lo que se descubre al abrir la ficha también cuenta.
        let nodos = self.nodos(id);
        let liberada = !nodos.is_empty() && nodos.iter().all(|i| self.liberado(a, *i));
        let veredicto = evidencias.iter().fold(capa.veredicto, |v, e| {
            match decidir(Some(v), std::slice::from_ref(e)) {
                // Lo que la persona ya ha aceptado no vuelve a bloquear.
                Veredicto::EnUso if liberada && e.tipo != T::Abierto => v.max(Veredicto::DecideTu),
                v => v,
            }
        });
        let t = |f: fn(&Texto) -> &String, es: &str, en: &str| match regla {
            Some(r) => rellenar(r, catalogo, &nombre, f),
            None => Textos {
                es: es.into(),
                en: en.into(),
            },
        };
        let (es, en) = descripcion(capa.categoria);
        let vista = ruta_visible(&a.ruta(nodo));
        let suelto = regla.is_none() || (u.contenedor && nodo != u.nodo);
        Some(Ficha {
            ruta: if grupo { format!("{vista} …") } else { vista },
            que_es: if suelto && capa.veredicto != Veredicto::Protegido {
                Textos {
                    es: es.into(),
                    en: en.into(),
                }
            } else {
                t(
                    |t| &t.what,
                    "No lo reconozco, pero está en un sitio protegido.",
                    "I do not recognise it, but it is in a protected place.",
                )
            },
            propietario: t(
                |t| &t.owner,
                "No lo sé: ninguna de mis reglas la reconoce.",
                "I do not know: none of my rules recognise it.",
            ),
            si_se_borra: t(
                |t| &t.if_deleted,
                "No lo sé. Si un programa la usa, podría fallar.",
                "I do not know. If a program uses it, that program could fail.",
            ),
            recuperar: t(
                |t| &t.recover,
                "Solo desde la papelera o una copia de seguridad.",
                "Only from the trash or a backup.",
            ),
            evidencias,
            veredicto,
            fuente: regla.filter(|r| r.verified).map(|r| r.source.clone()),
            herramienta: regla.and_then(|r| match &r.action {
                Accion::OfficialTool { command } => Some(command.join(" ")),
                Accion::Trash => None,
            }),
            liberada,
        })
    }

    /// Un grupo enseña, de cada comprobación, la respuesta más desfavorable.
    fn reunir(&self, id: u32) -> Vec<Evidencia> {
        let Some(Hijos::Capas(ids)) = self.fila(id).map(|f| &f.hijos) else {
            return Vec::new();
        };
        let mut v: Vec<Evidencia> = Vec::new();
        for i in ids {
            let Hijos::Unidad(k) = self.filas[self.indice[i]].hijos else {
                continue;
            };
            for e in &self.evidencias[k] {
                match v.iter_mut().find(|x| x.tipo == e.tipo) {
                    None => v.push(e.clone()),
                    Some(x) if gravedad(e.estado) > gravedad(x.estado) => *x = e.clone(),
                    Some(_) => {}
                }
            }
        }
        v
    }

    /// Unidades encontradas.
    #[must_use]
    pub fn clasificacion(&self) -> &Clasificacion {
        &self.clas
    }
}

/// Las carpetas que no se pudieron leer enteras y todas las que las contienen.
fn incompletas(a: &Arbol) -> HashSet<Indice> {
    let mut v = HashSet::new();
    for i in 0..u32::try_from(a.len()).unwrap_or(u32::MAX) {
        if a.vivo(i) && a.ver(i).es(marca::INCOMPLETA) {
            let mut j = Some(i);
            while let Some(k) = j.filter(|k| v.insert(*k)) {
                j = a.padre(k);
            }
        }
    }
    v
}

/// Depende de quién está fuera, y se sabe a qué parte apunta.
fn externa(t: T) -> bool {
    matches!(t, T::Referencia | T::Propietario)
}

fn abierta(ev: &[Evidencia]) -> bool {
    ev.iter()
        .any(|e| e.tipo == T::Abierto && e.estado == E::EnContra)
}

/// Una carpeta corriente es la suma de lo que tiene; una reconocida, un todo.
fn localizable(con_regla: bool, u: &Unidad, ev: &[Evidencia]) -> bool {
    (!con_regla || u.contenedor)
        && ev
            .iter()
            .any(|e| externa(e.tipo) && e.estado == E::EnContra)
}

fn gravedad(e: E) -> u8 {
    match e {
        E::AFavor => 0,
        E::NoComprobable => 1,
        E::EnContra => 2,
    }
}

pub(crate) fn corto(n: u64) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

pub(crate) fn iguales(s: String) -> Textos {
    Textos {
        es: s.clone(),
        en: s,
    }
}

pub(crate) fn rellenar(
    r: &Regla,
    c: &Catalogo,
    nombre: &str,
    f: impl Fn(&Texto) -> &String,
) -> Textos {
    let t = &c.textos[&r.text];
    let pon = |s: &str, app: &str, cmd: &str| {
        s.replace("{app}", app)
            .replace("{cmd}", cmd)
            .replace("{nombre}", nombre)
    };
    Textos {
        es: pon(f(&t.es), &r.app, &r.cmd),
        en: pon(
            f(&t.en),
            r.app_en.as_ref().unwrap_or(&r.app),
            r.cmd_en.as_ref().unwrap_or(&r.cmd),
        ),
    }
}

fn sin_regla(a: &Arbol, u: &Unidad) -> Categoria {
    if a.nombre(u.nodo).to_string_lossy().starts_with('.') {
        return Categoria::DatosApps;
    }
    u.domina.unwrap_or(Categoria::Desconocido)
}

fn descripcion(c: Categoria) -> (&'static str, &'static str) {
    use Categoria as C;
    match c {
        C::Fotos => (
            "Imágenes, por su extensión.",
            "Images, judging by their extension.",
        ),
        C::Video => (
            "Vídeo, por su extensión.",
            "Video, judging by its extension.",
        ),
        C::Audio => (
            "Audio, por su extensión.",
            "Audio, judging by its extension.",
        ),
        C::Documentos => (
            "Documentos, por su extensión.",
            "Documents, judging by their extension.",
        ),
        C::Comprimidos => (
            "Archivos comprimidos, por su extensión.",
            "Compressed files, judging by their extension.",
        ),
        C::Descargas => (
            "Instaladores o descargas, por su extensión.",
            "Installers or downloads, judging by their extension.",
        ),
        C::BasesDatos => (
            "Bases de datos, por su extensión. Algún programa las usa.",
            "Databases, judging by their extension. Some program uses them.",
        ),
        C::ModelosIa => (
            "Modelos de IA, por su extensión.",
            "AI models, judging by their extension.",
        ),
        C::MaquinasVirtuales => (
            "Discos de máquinas virtuales, por su extensión.",
            "Virtual machine disks, judging by their extension.",
        ),
        C::DatosApps => (
            "Datos de algún programa. No sé cuál.",
            "Data from some program. I do not know which one.",
        ),
        _ => (
            "No lo sé: no reconozco este contenido.",
            "I do not know: I do not recognise this content.",
        ),
    }
}
