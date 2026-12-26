use crate::borrado;
use crate::fallo::{Fallo, R};
use crate::inventario::{self, Inventario};
use crate::mover::{identidad, mover};
use crate::papelera::{self, Lugar, Objetivo, Papelera, papelera_del_sistema};
use diskspace_classify::Contexto;
use diskspace_classify::proteccion::protegida_real;
use diskspace_core::{
    AvanceOperacion, Categoria, ElementoPlan, EstadoElemento as E, EstadoRegistro, Evidencia,
    ModoLimpieza, MotivoLimpieza as M, Operacion, Plan, Textos, Veredicto, ruta_visible,
};
use diskspace_platform::{Identidad, Procesos, Tipo, Uso, describir, espacio};
use diskspace_store::{Elemento, Guardada, Notas, Registro};
use std::collections::HashMap;
use std::fs::{File, OpenOptions, TryLockError};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// Una lista más larga no se puede revisar de verdad.
const MAXIMO: usize = 5000;

/// Algo que se propone retirar, con lo que ya se sabe de ello.
#[derive(Debug, Clone)]
pub struct Candidato {
    /// Ruta en el análisis.
    pub ruta: PathBuf,
    /// Nombre visible.
    pub nombre: Textos,
    /// Tipo de contenido.
    pub categoria: Categoria,
    /// Veredicto recién comprobado.
    pub veredicto: Veredicto,
    /// Evidencias recién comprobadas.
    pub evidencias: Vec<Evidencia>,
    /// Consecuencia de retirarlo.
    pub si_se_borra: Textos,
    /// Cómo recuperarlo.
    pub recuperar: Textos,
    /// Orden oficial, si se limpia con otro programa.
    pub herramienta: Option<String>,
    /// Lo recuperable es un máximo.
    pub es_maximo: bool,
    /// Si se retira por ser una copia, las que se quedan. Vacío si no.
    pub testigos: Vec<PathBuf>,
}

/// Momentos en los que un cierre repentino deja algo a mitad.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Paso {
    /// Anotado; aún no se ha tocado nada.
    Registrado,
    /// La ficha de la papelera existe, aún vacía.
    FichaCreada,
    /// La papelera ya tiene la ficha, no el archivo.
    FichaEscrita,
    /// Ya está en la papelera, sin anotar.
    Movido,
    /// Restaurado, sin anotar.
    Devuelto,
    /// Ha desaparecido una parte del borrado definitivo.
    BorradaUnaParte,
    /// Borrado del todo, sin anotar.
    Borrado,
}

/// Impide que dos ventanas trabajen a la vez. El sistema lo suelta aunque la
/// app se cierre de golpe.
struct Cerrojo {
    _archivo: File,
}

/// Prepara, ejecuta, deshace y recuerda.
pub struct Taller {
    pub(crate) registro: Registro,
    carpeta: PathBuf,
    contexto: Contexto,
    papelera: Box<dyn Papelera>,
    paso: Box<dyn Fn(Paso) + Send + Sync>,
}

type Avisar<'a> = &'a mut dyn FnMut(AvanceOperacion);

impl Taller {
    /// Análisis anteriores y cosas ignoradas.
    pub fn notas(&mut self) -> Notas<'_> {
        self.registro.notas()
    }

    /// Abre el registro y comprueba en el disco lo que quedó a mitad.
    ///
    /// # Errors
    /// Si no se puede escribir el registro: entonces no se retira nada.
    pub fn abrir(carpeta: &Path, contexto: Contexto) -> R<(Self, EstadoRegistro)> {
        let p = papelera_del_sistema(&contexto);
        Self::con(carpeta, contexto, p, Box::new(|_| ()))
    }

    /// Con otra papelera y avisos en cada paso, para pruebas.
    ///
    /// # Errors
    /// Los de [`Taller::abrir`].
    pub fn con(
        carpeta: &Path,
        contexto: Contexto,
        papelera: Box<dyn Papelera>,
        paso: Box<dyn Fn(Paso) + Send + Sync>,
    ) -> R<(Self, EstadoRegistro)> {
        let (registro, danado) = Registro::abrir(carpeta)?;
        let mut t = Self {
            registro,
            carpeta: carpeta.canonicalize()?,
            contexto,
            papelera,
            paso,
        };
        let mut e = EstadoRegistro {
            danado: danado.as_deref().map(ruta_visible),
            ..EstadoRegistro::default()
        };
        // Si otra ventana está trabajando, lo que parece a mitad es suyo.
        if let Some(_c) = t.cerrojo()? {
            e.reconciliadas = t.reconciliar()?;
        }
        Ok((t, e))
    }

    fn cerrojo(&self) -> R<Option<Cerrojo>> {
        let f = OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(self.carpeta.join("en-uso.lock"))?;
        // Un proceso recién lanzado retiene una copia unos milisegundos.
        for _ in 0..10 {
            match f.try_lock() {
                Ok(()) => return Ok(Some(Cerrojo { _archivo: f })),
                Err(TryLockError::WouldBlock) => std::thread::sleep(Duration::from_millis(30)),
                Err(TryLockError::Error(e)) => return Err(e.into()),
            }
        }
        Ok(None)
    }

    /// Cerrojo para actuar. Antes de nada, arregla lo que otra ventana dejara a mitad.
    fn en_exclusiva(&mut self) -> R<Cerrojo> {
        let c = self
            .cerrojo()?
            .ok_or_else(|| Fallo::con(M::EnUso, "Diskspace ya está trabajando en otra ventana"))?;
        self.reconciliar()?;
        Ok(c)
    }

    /// Prepara un plan y lo guarda. Lo que no se puede retirar aparece con su
    /// motivo. Nada cambia en el disco.
    ///
    /// # Errors
    /// Si no hay nada, hay demasiado o no se puede guardar.
    pub fn planificar(&mut self, candidatos: Vec<Candidato>) -> R<Plan> {
        if candidatos.len() > MAXIMO {
            return Err(Fallo::con(
                M::Otro,
                format!("son más de {MAXIMO} elementos: elige menos cosas a la vez"),
            ));
        }
        let procesos = Procesos::tomar();
        let mut v: Vec<Elemento> = candidatos
            .into_iter()
            .map(|c| self.preparar(c, &procesos))
            .collect();
        // De un grupo de copias nunca se prepara la retirada de todas.
        let rutas: Vec<PathBuf> = v.iter().map(|e| e.ruta.clone()).collect();
        for e in v
            .iter_mut()
            .filter(|e| e.motivo.is_none() && es_copia(e) && se_quedan(e, &rutas).next().is_none())
        {
            e.motivo = Some(M::SinCopia);
            e.datos.motivo = e.motivo;
        }
        // Lo que ya va dentro de otro elemento no se cuenta dos veces.
        v.sort_by(|a, b| a.ruta.cmp(&b.ruta));
        let mut fuera: Option<PathBuf> = None;
        v.retain(|e| {
            let repetido = fuera.as_ref().is_some_and(|f| e.ruta.starts_with(f));
            if !repetido && e.motivo.is_none() {
                fuera = Some(e.ruta.clone());
            }
            !repetido
        });
        self.lo_que_no_cabe(&mut v);
        v.sort_by(|a, b| {
            let clave = |e: &Elemento| (e.motivo.is_some(), std::cmp::Reverse(e.datos.veredicto));
            clave(a)
                .cmp(&clave(b))
                .then(b.datos.en_disco.cmp(&a.datos.en_disco))
        });
        let instantaneas = v.iter().any(|e| {
            e.ruta
                .parent()
                .and_then(|p| diskspace_platform::volumen(p).ok())
                .is_some_and(|x| x.admite_instantaneas())
        });
        let creado = ahora();
        let id = self.registro.guardar_plan(creado, instantaneas, &mut v)?;
        Ok(Plan {
            id,
            creado,
            elementos: v.into_iter().map(|e| e.datos).collect(),
            instantaneas,
        })
    }

    /// Aparta lo que no cabe en la papelera de su disco, contando lo que ya hay
    /// en ella y lo anterior del plan: Windows haría sitio borrando lo antiguo.
    fn lo_que_no_cabe(&self, v: &mut [Elemento]) {
        let mut huecos = std::collections::HashMap::new();
        for e in v.iter_mut().filter(|e| e.motivo.is_none()) {
            let hueco = huecos
                .entry(e.identidad.volumen)
                .or_insert_with(|| self.papelera.hueco(&e.ruta));
            let Some(h) = hueco else { continue };
            let ocupa = e.datos.en_disco;
            if ocupa <= *h {
                *h -= ocupa;
            } else {
                e.motivo = Some(M::SinPapelera);
                e.datos.motivo = e.motivo;
            }
        }
    }

    fn preparar(&self, c: Candidato, procesos: &Procesos) -> Elemento {
        let ruta = resolver(&c.ruta);
        let r = self.examinar(&ruta, &c, procesos);
        let (inv, fallo) = match r {
            Ok((i, f)) => (Some(i), f),
            Err(f) => (None, Some(f)),
        };
        let n = |f: fn(&Inventario) -> u64| inv.as_ref().map_or(0, f);
        let (motivo, detalle) = fallo.map_or((None, None), |f| (Some(f.motivo), f.detalle));
        Elemento {
            id: 0,
            datos: ElementoPlan {
                id: 0,
                ruta: ruta_visible(&ruta),
                veredicto: match motivo {
                    Some(M::Protegido | M::Ilegible) => Veredicto::Protegido,
                    Some(M::EnUso) => c.veredicto.max(Veredicto::EnUso),
                    _ => c.veredicto,
                },
                en_disco: n(|i| i.en_disco),
                recuperable: n(|i| i.recuperable),
                recuperable_es_maximo: c.es_maximo,
                archivos: u32::try_from(n(|i| i.archivos)).unwrap_or(u32::MAX),
                nube: inv.as_ref().is_some_and(|i| i.nube)
                    || self.contexto.nubes.iter().any(|x| {
                        self.contexto
                            .so
                            .partes(&ruta.to_string_lossy())
                            .starts_with(x)
                    }),
                nombre: c.nombre,
                categoria: c.categoria,
                si_se_borra: c.si_se_borra,
                recuperar: c.recuperar,
                herramienta: c.herramienta,
                evidencias: c.evidencias,
                motivo,
                detalle: detalle.clone(),
            },
            identidad: inv.as_ref().map_or(
                Identidad {
                    volumen: 0,
                    archivo: 0,
                },
                |i| i.id,
            ),
            huella: inv.map_or([0; 32], |i| i.huella),
            ruta,
            estado: E::Pendiente,
            motivo,
            detalle,
            lugar: None,
            info: None,
            destino: None,
            testigos: c.testigos.iter().map(|t| resolver(t)).collect(),
        }
    }

    /// Todo lo que impide retirar algo, en este momento.
    fn examinar(
        &self,
        ruta: &Path,
        c: &Candidato,
        procesos: &Procesos,
    ) -> R<(Inventario, Option<Fallo>)> {
        if papelera::dentro(ruta) {
            return Err(M::YaEnPapelera.into());
        }
        if c.herramienta.is_some() {
            return Err(M::Herramienta.into());
        }
        let inv = self.mirar(ruta, procesos, true)?;
        match c.veredicto {
            Veredicto::Protegido => return Err(M::Protegido.into()),
            Veredicto::EnUso => return Err(M::EnUso.into()),
            _ => {}
        }
        // Sin papelera aún cabe el borrado definitivo, si la persona lo pide.
        let sin = (!self.papelera.disponible(ruta)).then(|| M::SinPapelera.into());
        Ok((inv, sin))
    }

    /// Comprobaciones que se repiten justo antes de actuar.
    fn mirar(&self, ruta: &Path, procesos: &Procesos, recordar: bool) -> R<Inventario> {
        match describir(ruta)?.tipo {
            Tipo::Enlace => return Err(M::Enlace.into()),
            Tipo::Archivo | Tipo::Carpeta => {}
            Tipo::Otro => return Err(Fallo::con(M::Otro, "no es un archivo ni una carpeta")),
        }
        // En medio de la ruta no puede haber enlaces nuevos.
        let madre = ruta.parent().ok_or(M::Protegido)?;
        if madre.canonicalize()? != madre {
            return Err(M::Cambiado.into());
        }
        if protegida_real(ruta, &self.contexto).is_some() || self.propio(ruta) {
            return Err(M::Protegido.into());
        }
        let inv = if recordar {
            inventario::tomar_estable(ruta, &self.contexto)?
        } else {
            inventario::tomar(ruta, Some(&self.contexto))?
        };
        let archivos = |max: usize| (inv.rutas.len() <= max).then(|| inv.rutas.clone());
        if let Uso::Abierto(quien) = procesos.usa(ruta, &archivos) {
            return Err(Fallo::con(M::EnUso, quien));
        }
        Ok(inv)
    }

    /// El programa y los datos de Diskspace.
    fn propio(&self, ruta: &Path) -> bool {
        self.carpeta.starts_with(ruta)
            || ruta.starts_with(&self.carpeta)
            || std::env::current_exe()
                .and_then(|e| e.canonicalize())
                .is_ok_and(|e| e.starts_with(ruta))
    }

    /// Ejecuta un plan ya revisado. De sus elementos solo toca los `elegidos`.
    /// Cada uno se vuelve a comprobar; si algo no coincide, se omite.
    ///
    /// # Errors
    /// Si el plan no existe, ya se usó o no se puede escribir el registro.
    pub fn ejecutar(
        &mut self,
        plan: u32,
        modo: ModoLimpieza,
        elegidos: &[u32],
        cancelar: &AtomicBool,
        avisar: Avisar<'_>,
    ) -> R<Operacion> {
        self.ejecutar_con(plan, modo, elegidos, false, cancelar, avisar)
    }

    /// Como [`Self::ejecutar`]. Con `personales`, la persona ha leído los riesgos y
    /// pide borrar para siempre también varios elementos suyos a la vez.
    /// No abre nada más: lo protegido y lo que está en uso se quedan igual.
    ///
    /// # Errors
    /// Los de [`Self::ejecutar`].
    pub fn ejecutar_con(
        &mut self,
        plan: u32,
        modo: ModoLimpieza,
        elegidos: &[u32],
        personales: bool,
        cancelar: &AtomicBool,
        avisar: Avisar<'_>,
    ) -> R<Operacion> {
        let _c = self.en_exclusiva()?;
        let g = self.buscar_plan(plan)?;
        let lista: Vec<Elemento> = g
            .elementos
            .into_iter()
            .filter(|e| elegidos.contains(&e.id))
            .collect();
        if lista.is_empty() {
            return Err(Fallo::con(M::Otro, "no hay nada elegido"));
        }
        let discos = discos(&lista);
        let antes = libre(&discos);
        let ids: Vec<u32> = lista.iter().map(|e| e.id).collect();
        if !self.registro.empezar(plan, modo, &ids, ahora(), antes)? {
            return Err(Fallo::con(M::Otro, "ese plan ya se ha usado"));
        }
        let rutas: Vec<PathBuf> = lista.iter().map(|e| e.ruta.clone()).collect();
        let personal_en_grupo = !personales && modo == ModoLimpieza::Definitivo && lista.len() > 1;
        let mut procesos = (Instant::now(), Procesos::tomar());
        let total = lista.len();
        let mut detenida = false;
        for (n, mut e) in lista.into_iter().enumerate() {
            avisar(avance(n, total, &e.datos.nombre));
            detenida = detenida || cancelar.load(Ordering::Relaxed);
            // Quién usa qué cambia: la foto no puede tener más de un segundo.
            if procesos.0.elapsed() > Duration::from_secs(1) {
                procesos = (Instant::now(), Procesos::tomar());
            }
            let r = if detenida {
                Err(M::Cancelado.into())
            } else if personal_en_grupo && e.datos.veredicto >= Veredicto::DecideTu {
                Err(M::PersonalEnGrupo.into())
            } else {
                self.retirar(&mut e, modo, &procesos.1, &rutas, cancelar)
            };
            if let Err(f) = r {
                self.no_hecho(&mut e, f)?;
            }
        }
        let despues = libre(&discos);
        self.registro.terminar(plan, despues, detenida)?;
        self.operacion(plan)
    }

    fn buscar_plan(&self, id: u32) -> R<Guardada> {
        self.registro
            .operacion(id)?
            .filter(|g| g.modo.is_none())
            .ok_or_else(|| Fallo::con(M::Otro, "ese plan no existe o ya se ha usado"))
    }

    fn retirar(
        &self,
        e: &mut Elemento,
        modo: ModoLimpieza,
        procesos: &Procesos,
        se_van: &[PathBuf],
        cancelar: &AtomicBool,
    ) -> R<()> {
        // Lo rechazado al preparar no se puede colar ahora.
        match e.motivo {
            None => {}
            Some(M::SinPapelera) if modo == ModoLimpieza::Definitivo => {}
            Some(m) => {
                return Err(Fallo {
                    motivo: m,
                    detalle: e.detalle.clone(),
                });
            }
        }
        if e.datos.veredicto >= Veredicto::EnUso {
            return Err(M::Protegido.into());
        }
        let inv = self.mirar(&e.ruta, procesos, false)?;
        if inv.id != e.identidad || inv.huella != e.huella {
            return Err(M::Cambiado.into());
        }
        if es_copia(e) {
            queda_otra(&e.ruta, e, se_van, cancelar)?;
        }
        (e.motivo, e.detalle) = (None, None);
        match modo {
            ModoLimpieza::Papelera => self.a_papelera(e),
            ModoLimpieza::Definitivo => self.borrar(e, &inv),
        }
    }

    fn a_papelera(&self, e: &mut Elemento) -> R<()> {
        e.estado = E::Moviendo;
        let ruta = e.ruta.clone();
        let o = Objetivo {
            ruta: &ruta,
            id: e.identidad,
        };
        let r = self.papelera.enviar(
            o,
            &mut |l| {
                (e.lugar, e.info) = (l.archivo.clone(), l.info.clone());
                Ok(self.registro.anotar(e)?)
            },
            &*self.paso,
        );
        match r {
            Ok(l) => {
                (e.lugar, e.info) = (l.archivo, l.info);
                e.estado = E::EnPapelera;
                Ok(self.registro.anotar(e)?)
            }
            Err(f) => {
                // Si algo se quedó allí, se anota lo que es para poder devolverlo,
                // aunque otro programa haya vuelto a ocupar su sitio.
                if let Some(id) = e.lugar.as_deref().and_then(identidad) {
                    e.identidad = id;
                    e.estado = E::EnPapelera;
                    (e.motivo, e.detalle) = (Some(f.motivo), f.detalle);
                    return Ok(self.registro.anotar(e)?);
                }
                if e.lugar.is_some() && identidad(&ruta).is_none() && ausente(&ruta, e) {
                    (e.motivo, e.detalle) = (Some(M::SinDisco), f.detalle);
                    return Ok(self.registro.anotar(e)?);
                }
                Err(f)
            }
        }
    }

    /// Borra para siempre lo que hay en su sitio o en la papelera.
    fn borrar(&self, e: &mut Elemento, inv: &Inventario) -> R<()> {
        let donde = e.lugar.clone().unwrap_or_else(|| e.ruta.clone());
        e.estado = E::Borrando;
        self.registro.anotar(e)?;
        (self.paso)(Paso::Registrado);
        let r = borrado::borrar(&donde, inv, &mut || (self.paso)(Paso::BorradaUnaParte));
        match r {
            Ok(0) => {
                (self.paso)(Paso::Borrado);
                self.quitar_ficha(e);
                e.estado = E::Borrado;
            }
            // Ha aparecido o cambiado algo: eso se queda.
            Ok(_) => (e.estado, e.motivo) = (E::AMedias, Some(M::Cambiado)),
            Err(f) => {
                (e.motivo, e.detalle) = (Some(f.motivo), f.detalle);
                e.estado = self.tras_borrado(e, &donde);
                if e.estado == E::Borrando {
                    e.motivo = Some(M::SinDisco);
                }
            }
        }
        Ok(self.registro.anotar(e)?)
    }

    /// Cómo ha quedado algo que se estaba borrando.
    fn tras_borrado(&self, e: &Elemento, donde: &Path) -> E {
        match identidad(donde) {
            // Que no se vea porque falta su disco no es haberlo borrado.
            None if ausente(donde, e) => E::Borrando,
            None => E::Borrado,
            Some(id) if id.archivo != e.identidad.archivo => E::Perdido,
            Some(_) => {
                let igual = inventario::tomar(donde, None).is_ok_and(|i| i.huella == e.huella);
                match (igual, e.lugar.is_some()) {
                    (true, true) => E::EnPapelera,
                    (true, false) => E::Omitido,
                    (false, _) => E::AMedias,
                }
            }
        }
    }

    /// Quita la ficha que la papelera guardaba de algo que ya no está en ella.
    fn quitar_ficha(&self, e: &mut Elemento) {
        let vacio = |l: &Path| l.symlink_metadata().is_err();
        if let (Some(l), Some(i)) = (&e.lugar, &e.info)
            && vacio(l)
            && (cfg!(windows) || self.papelera.describe(i, &e.ruta))
        {
            // Si no se puede, queda una ficha sin archivo: molesta, pero no pierde nada.
            let _ = std::fs::remove_file(i);
        }
        (e.lugar, e.info) = (None, None);
    }

    fn no_hecho(&self, e: &mut Elemento, f: Fallo) -> R<()> {
        e.estado = E::Omitido;
        (e.lugar, e.info) = (None, None);
        let falta = f.motivo == M::Desaparecido && ausente(&e.ruta, e);
        e.motivo = Some(if falta { M::SinDisco } else { f.motivo });
        e.detalle = f.detalle;
        Ok(self.registro.anotar(e)?)
    }

    /// Devuelve elementos a su sitio. Con `otro_nombre`, si el sitio está
    /// ocupado usa un nombre parecido; nunca sobrescribe.
    ///
    /// # Errors
    /// Si no se puede escribir el registro.
    pub fn restaurar(
        &mut self,
        ids: &[u32],
        otro_nombre: bool,
        cancelar: &AtomicBool,
        avisar: Avisar<'_>,
    ) -> R<Vec<Operacion>> {
        let _c = self.en_exclusiva()?;
        self.con_cada_uno(ids, cancelar, avisar, |t, e| {
            if e.estado != E::EnPapelera {
                return Ok(());
            }
            if let Err(f) = t.devolver(e, otro_nombre) {
                if e.estado == E::Restaurando && !t.sigue(e) && ausente(&e.ruta, e) {
                    // A medio camino: se sabrá cuando vuelva el disco.
                    (e.motivo, e.detalle) = (Some(M::SinDisco), f.detalle);
                } else {
                    // Si ahora no se ve, no se da por perdido: su disco puede
                    // volver. Al mostrarlo se dice que falta.
                    e.estado = E::EnPapelera;
                    e.destino = None;
                    (e.motivo, e.detalle) = (Some(f.motivo), f.detalle);
                }
                t.registro.anotar(e)?;
            }
            Ok(())
        })
    }

    fn devolver(&self, e: &mut Elemento, otro_nombre: bool) -> R<()> {
        let lugar = e.lugar.clone().ok_or(M::SinRastro)?;
        self.reconocer(e);
        if identidad(&lugar) != Some(e.identidad) {
            return Err(M::SinRastro.into());
        }
        if let Some(m) = e.ruta.parent() {
            // Si su carpeta ya no existe, se vuelve a crear.
            std::fs::create_dir_all(m)?;
        }
        for n in 0..1000 {
            let destino = if n == 0 {
                e.ruta.clone()
            } else {
                parecido(&e.ruta, n)
            };
            if destino.symlink_metadata().is_err() {
                e.estado = E::Restaurando;
                e.destino = (n > 0).then(|| destino.clone());
                self.registro.anotar(e)?;
                (self.paso)(Paso::Registrado);
                match mover(&lugar, &destino, e.identidad) {
                    Ok(()) => {
                        (self.paso)(Paso::Devuelto);
                        self.quitar_ficha(e);
                        e.estado = E::Restaurado;
                        (e.motivo, e.detalle) = (None, e.destino.as_deref().map(ruta_visible));
                        return Ok(self.registro.anotar(e)?);
                    }
                    Err(f) if f.motivo == M::DestinoOcupado => {}
                    Err(f) => return Err(f),
                }
            }
            if !otro_nombre {
                return Err(M::DestinoOcupado.into());
            }
        }
        Err(M::DestinoOcupado.into())
    }

    /// Borra para siempre cosas que Diskspace envió a la papelera, y nada más.
    ///
    /// # Errors
    /// Si no se puede escribir el registro.
    pub fn vaciar(
        &mut self,
        ids: &[u32],
        cancelar: &AtomicBool,
        avisar: Avisar<'_>,
    ) -> R<Vec<Operacion>> {
        let _c = self.en_exclusiva()?;
        let mut lista = Vec::new();
        for id in ids {
            lista.extend(self.registro.elemento(*id)?.map(|x| x.1));
        }
        let discos = discos(&lista);
        let antes = libre(&discos);
        let ops = self.con_cada_uno(ids, cancelar, avisar, |t, e| {
            // De lo que quedó a medias se puede terminar de borrar el resto.
            let a_medias = e.estado == E::AMedias;
            let Some(lugar) = e
                .lugar
                .clone()
                .filter(|_| a_medias || e.estado == E::EnPapelera)
            else {
                return Ok(());
            };
            // El resto de un borrado no tiene huella con la que compararse.
            if !a_medias {
                t.reconocer(e);
            }
            let inv = inventario::tomar(&lugar, None).and_then(|i| {
                if i.id != e.identidad || (!a_medias && i.huella != e.huella) {
                    return Err(M::Cambiado.into());
                }
                // La que se conservó puede haber desaparecido desde entonces.
                if es_copia(e) && !a_medias {
                    queda_otra(&lugar, e, &[], cancelar)?;
                }
                Ok(i)
            });
            match inv {
                Ok(i) => {
                    (e.motivo, e.detalle) = (None, None);
                    t.borrar(e, &i)
                }
                Err(f) => {
                    (e.motivo, e.detalle) = (Some(f.motivo), f.detalle);
                    Ok(t.registro.anotar(e)?)
                }
            }
        })?;
        let despues = libre(&discos);
        // Lo medido es de todo el vaciado: solo se atribuye si fue de una operación.
        if let ([o], Some(a), Some(d)) = (ops.as_slice(), antes, despues) {
            self.registro.medir(o.id, a, d)?;
            return Ok(vec![self.operacion(o.id)?]);
        }
        Ok(ops)
    }

    fn con_cada_uno(
        &self,
        ids: &[u32],
        cancelar: &AtomicBool,
        avisar: Avisar<'_>,
        f: impl Fn(&Self, &mut Elemento) -> R<()>,
    ) -> R<Vec<Operacion>> {
        let mut ops: Vec<u32> = Vec::new();
        for (n, id) in ids.iter().enumerate() {
            if cancelar.load(Ordering::Relaxed) {
                break;
            }
            let Some((op, mut e)) = self.registro.elemento(*id)? else {
                continue;
            };
            avisar(avance(n, ids.len(), &e.datos.nombre));
            f(self, &mut e)?;
            if !ops.contains(&op) {
                ops.push(op);
            }
        }
        ops.into_iter().map(|o| self.operacion(o)).collect()
    }

    fn sigue(&self, e: &Elemento) -> bool {
        e.lugar.as_deref().is_some_and(|l| es_el_mismo(l, e))
    }

    /// Un disco puede volver con otro número de volumen: al reconectarlo, o al
    /// reiniciar con Btrfs o APFS. Si lo anotado sigue donde se dejó, se
    /// apunta el número de ahora.
    fn reconocer(&self, e: &mut Elemento) {
        if let Some(id) = e.lugar.as_deref().and_then(identidad)
            && id.archivo == e.identidad.archivo
        {
            e.identidad = id;
        }
    }

    fn operacion(&self, id: u32) -> R<Operacion> {
        let g = self
            .registro
            .operacion(id)?
            .ok_or_else(|| Fallo::con(M::Otro, "esa operación no existe"))?;
        Ok(g.vista(&|e| self.sigue(e)))
    }

    /// Las operaciones hechas, de la más reciente a la más antigua.
    ///
    /// # Errors
    /// Los de lectura del registro.
    pub fn historial(&self) -> R<Vec<Operacion>> {
        Ok(self
            .registro
            .historial(500)?
            .iter()
            .map(|g| g.vista(&|e| self.sigue(e)))
            .collect())
    }

    /// Un plan guardado, tal como se revisó.
    ///
    /// # Errors
    /// Si no existe o ya se usó.
    pub fn plan(&self, id: u32) -> R<Plan> {
        let g = self.buscar_plan(id)?;
        Ok(Plan {
            id,
            creado: g.fecha,
            instantaneas: g.instantaneas,
            elementos: g.elementos.into_iter().map(|e| e.datos).collect(),
        })
    }

    /// Todas las rutas reales de unos elementos: su sitio, su destino y su
    /// lugar en la papelera. Sirve para actualizar un análisis.
    ///
    /// # Errors
    /// Los de lectura del registro.
    pub fn rutas(&self, ids: &[u32]) -> R<Vec<PathBuf>> {
        let mut r = Vec::new();
        for id in ids {
            if let Some((_, e)) = self.registro.elemento(*id)? {
                r.extend(
                    [Some(e.ruta), e.destino, e.lugar, e.info]
                        .into_iter()
                        .flatten(),
                );
            }
        }
        Ok(r)
    }

    /// Compara el registro con el disco después de un cierre repentino.
    fn reconciliar(&mut self) -> R<Vec<Operacion>> {
        let mut r = Vec::new();
        for g in self.registro.a_mitad()? {
            let mut aclarado = !g.terminada;
            for mut e in g.elementos {
                let antes = e.clone();
                self.aclarar(&mut e);
                if e != antes {
                    self.registro.anotar(&e)?;
                }
                aclarado |= e.estado != antes.estado;
            }
            // Lo que sigue esperando a su disco no se anuncia en cada arranque.
            if aclarado {
                self.registro.cerrar_interrumpida(g.id)?;
                r.push(self.operacion(g.id)?);
            }
        }
        Ok(r)
    }

    /// Averigua cómo quedó un elemento que estaba a mitad.
    fn aclarar(&self, e: &mut Elemento) {
        let interrumpido = |e: &mut Elemento| {
            e.estado = E::Omitido;
            (e.motivo, e.detalle) = (Some(M::Interrumpido), None);
        };
        match e.estado {
            E::Pendiente => interrumpido(e),
            E::Moviendo => {
                let l = if self.sigue(e) {
                    Some(Lugar {
                        archivo: e.lugar.clone(),
                        info: e.info.clone(),
                    })
                } else {
                    self.papelera.buscar(Objetivo {
                        ruta: &e.ruta,
                        id: Identidad {
                            volumen: e
                                .ruta
                                .parent()
                                .and_then(identidad)
                                .map_or(e.identidad.volumen, |i| i.volumen),
                            ..e.identidad
                        },
                    })
                };
                if let Some(l) = l {
                    (e.lugar, e.info) = (l.archivo, l.info);
                    e.estado = E::EnPapelera;
                    e.motivo = None;
                } else if ausente(&e.ruta, e) {
                    e.motivo = Some(M::SinDisco);
                } else {
                    self.quitar_ficha(e);
                    if es_el_mismo(&e.ruta, e) {
                        interrumpido(e);
                    } else {
                        (e.estado, e.motivo) = (E::Perdido, Some(M::SinRastro));
                    }
                }
            }
            E::Restaurando => {
                let destino = e.destino.clone().unwrap_or_else(|| e.ruta.clone());
                if es_el_mismo(&destino, e) {
                    self.quitar_ficha(e);
                    e.estado = E::Restaurado;
                    (e.motivo, e.detalle) = (None, e.destino.as_deref().map(ruta_visible));
                } else if self.sigue(e) {
                    e.estado = E::EnPapelera;
                    e.motivo = None;
                } else if ausente(&destino, e) {
                    e.motivo = Some(M::SinDisco);
                } else {
                    (e.estado, e.motivo) = (E::Perdido, Some(M::SinRastro));
                }
            }
            E::Borrando => {
                let donde = e.lugar.clone().unwrap_or_else(|| e.ruta.clone());
                e.estado = self.tras_borrado(e, &donde);
                match e.estado {
                    E::Borrado => {
                        self.quitar_ficha(e);
                        e.motivo = None;
                    }
                    E::Borrando => e.motivo = Some(M::SinDisco),
                    _ => e.motivo = Some(M::Interrumpido),
                }
            }
            _ => {}
        }
    }
}

/// La carpeta que lo contiene se resuelve; el último nombre, no.
fn resolver(p: &Path) -> PathBuf {
    match (p.parent(), p.file_name()) {
        (Some(m), Some(n)) => m
            .canonicalize()
            .map_or_else(|_| p.to_owned(), |m| m.join(n)),
        _ => p.to_owned(),
    }
}

fn es_copia(e: &Elemento) -> bool {
    e.datos.categoria == Categoria::Duplicados || !e.testigos.is_empty()
}

/// Las copias que no están entre lo que se va a retirar ni en la papelera.
fn se_quedan<'a>(e: &'a Elemento, se_van: &'a [PathBuf]) -> impl Iterator<Item = &'a PathBuf> {
    e.testigos
        .iter()
        .filter(|t| !se_van.iter().any(|r| t.starts_with(r)) && !papelera::dentro(t))
}

/// Exige que ahora mismo exista otro archivo con el mismo contenido, comparado
/// byte a byte. `donde` es el que se va a retirar.
fn queda_otra(donde: &Path, e: &Elemento, se_van: &[PathBuf], cancelar: &AtomicBool) -> R<()> {
    let propia = identidad(donde).ok_or(M::Desaparecido)?;
    for t in se_quedan(e, se_van) {
        // Otro nombre del mismo archivo no es una copia.
        if resolver(t) != *t || identidad(t).is_none_or(|i| i == propia) {
            continue;
        }
        if diskspace_dupes::iguales(donde, t, cancelar).unwrap_or(false) {
            return Ok(());
        }
        if cancelar.load(Ordering::Relaxed) {
            return Err(M::Cancelado.into());
        }
    }
    Err(M::SinCopia.into())
}

/// El archivo anotado, aunque su disco tenga ahora otro número.
fn es_el_mismo(p: &Path, e: &Elemento) -> bool {
    identidad(p).is_some_and(|i| i.archivo == e.identidad.archivo)
}

fn avance(n: usize, total: usize, nombre: &Textos) -> AvanceOperacion {
    AvanceOperacion {
        hechos: u32::try_from(n).unwrap_or(u32::MAX),
        total: u32::try_from(total).unwrap_or(u32::MAX),
        nombre: nombre.clone(),
    }
}

/// No se ve y su disco tampoco: lo que hay en su lugar es de otro volumen.
fn ausente(p: &Path, e: &Elemento) -> bool {
    identidad(p).is_none()
        && p.ancestors().find_map(identidad).map(|i| i.volumen) != Some(e.identidad.volumen)
}

/// Una carpeta de cada disco afectado, con su número de volumen.
fn discos(v: &[Elemento]) -> Vec<(u64, PathBuf)> {
    let m: HashMap<u64, PathBuf> = v
        .iter()
        .filter_map(|e| {
            Some((
                e.identidad.volumen,
                e.ruta.ancestors().skip(1).find(|p| p.is_dir())?.to_owned(),
            ))
        })
        .collect();
    m.into_values()
        .filter_map(|p| Some((identidad(&p)?.volumen, p)))
        .collect()
}

/// Espacio libre, o nada si alguno se ha desconectado: mediría otro disco.
fn libre(discos: &[(u64, PathBuf)]) -> Option<u64> {
    discos
        .iter()
        .map(|(v, d)| {
            (identidad(d)?.volumen == *v)
                .then(|| espacio(d).ok().map(|e| e.disponible))
                .flatten()
        })
        .sum()
}

/// `foto.jpg` → `foto (restaurado).jpg`, `foto (restaurado 2).jpg`…
fn parecido(p: &Path, n: u32) -> PathBuf {
    let mut s = p.file_stem().unwrap_or_default().to_owned();
    s.push(if n == 1 {
        " (restaurado)".to_owned()
    } else {
        format!(" (restaurado {n})")
    });
    if let Some(e) = p.extension() {
        s.push(".");
        s.push(e);
    }
    p.with_file_name(s)
}

fn ahora() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|d| i64::try_from(d.as_millis()).ok())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nombres_parecidos() {
        let p = |n| parecido(Path::new("/a/foto.jpg"), n);
        assert_eq!(p(1), Path::new("/a/foto (restaurado).jpg"));
        assert_eq!(p(2), Path::new("/a/foto (restaurado 2).jpg"));
        assert_eq!(
            parecido(Path::new("/a/.env"), 1),
            Path::new("/a/.env (restaurado)")
        );
    }
}
