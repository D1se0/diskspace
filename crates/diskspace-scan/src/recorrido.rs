use crate::arbol::{Arbol, Indice, RAIZ, marca};
use crate::{Analisis, Clase, Error, Problema};
use diskspace_platform::{self as so, Entrada, Tipo};
use std::collections::HashSet;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

const RITMO: Duration = Duration::from_millis(100);

fn cerrojo<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    // Solo se envenena si otro hilo entra en pánico, y `scope` ya lo propaga.
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Ajustes del análisis.
#[derive(Debug, Clone)]
pub struct Opciones {
    /// Hilos de lectura.
    pub hilos: usize,
}

impl Default for Opciones {
    fn default() -> Self {
        // Es sobre todo espera de disco: con pocos núcleos conviene ir por encima.
        let n = std::thread::available_parallelism().map_or(4, usize::from);
        Self {
            hilos: (n * 2).clamp(4, 16),
        }
    }
}

/// Permite cancelar y pausar desde otro hilo.
#[derive(Debug, Default)]
pub struct Control {
    cancelado: AtomicBool,
    pausado: Mutex<bool>,
    cambio: Condvar,
}

impl Control {
    /// Detiene el análisis; se conserva lo leído.
    pub fn cancelar(&self) {
        self.cancelado.store(true, Ordering::Relaxed);
        drop(cerrojo(&self.pausado));
        self.cambio.notify_all();
    }

    /// Pausa o reanuda.
    pub fn pausar(&self, si: bool) {
        *cerrojo(&self.pausado) = si;
        self.cambio.notify_all();
    }

    /// Se ha pedido parar.
    #[must_use]
    pub fn cancelado(&self) -> bool {
        self.cancelado.load(Ordering::Relaxed)
    }

    /// Está en pausa.
    #[must_use]
    pub fn pausado(&self) -> bool {
        *cerrojo(&self.pausado)
    }

    /// Espera mientras dure la pausa. Devuelve `false` si hay que parar.
    fn seguir(&self) -> bool {
        let mut p = cerrojo(&self.pausado);
        while *p && !self.cancelado() {
            p = self.cambio.wait(p).unwrap_or_else(PoisonError::into_inner);
        }
        !self.cancelado()
    }
}

/// Estado del análisis en un momento dado. Sin porcentaje: no se puede saber.
#[derive(Debug, Clone)]
pub struct Progreso {
    /// Elementos leídos.
    pub elementos: u64,
    /// Bytes en disco encontrados.
    pub en_disco: u64,
    /// Carpetas o elementos que no se han podido leer.
    pub problemas: usize,
    /// Carpeta más reciente.
    pub zona: PathBuf,
    /// Tiempo transcurrido.
    pub tiempo: Duration,
}

#[derive(Default)]
struct Cola {
    /// Pila: recorrer en profundidad mantiene pequeña la lista de pendientes.
    pendientes: Vec<(Indice, PathBuf)>,
    /// Carpetas en la pila o en manos de un hilo.
    vivas: usize,
}

struct Estado<'a> {
    arbol: Mutex<&'a mut Arbol>,
    problemas: Mutex<&'a mut Vec<Problema>>,
    cola: Mutex<Cola>,
    hay_trabajo: Condvar,
    zona: Mutex<PathBuf>,
    primero: Mutex<Option<Duration>>,
    montajes: HashSet<PathBuf>,
    control: &'a Control,
    inicio: Instant,
}

impl Estado<'_> {
    fn anotar(&self, ruta: &Path, e: &io::Error) {
        let clase = match e.kind() {
            io::ErrorKind::PermissionDenied => Clase::SinPermiso,
            io::ErrorKind::NotFound => Clase::Desaparecido,
            _ => Clase::Otro,
        };
        cerrojo(&self.problemas).push(Problema {
            ruta: ruta.to_owned(),
            clase,
            detalle: e.to_string(),
        });
    }

    fn trabajar(&self) {
        loop {
            let (indice, ruta) = {
                let mut c = cerrojo(&self.cola);
                loop {
                    if self.control.cancelado() || c.vivas == 0 {
                        return;
                    }
                    if let Some(x) = c.pendientes.pop() {
                        break x;
                    }
                    c = self
                        .hay_trabajo
                        .wait(c)
                        .unwrap_or_else(PoisonError::into_inner);
                }
            };
            let nuevas = self.leer(indice, &ruta);
            let mut c = cerrojo(&self.cola);
            c.vivas = c.vivas + nuevas.len() - 1;
            c.pendientes.extend(nuevas);
            let acabado = c.vivas == 0;
            let hay = c.pendientes.len();
            drop(c);
            if acabado || hay > 1 {
                self.hay_trabajo.notify_all();
            }
        }
    }

    fn leer(&self, indice: Indice, ruta: &Path) -> Vec<(Indice, PathBuf)> {
        let mut entradas: Vec<(Entrada, u16)> = Vec::new();
        let mut incompleta = !self.control.seguir();
        if !incompleta {
            let r = so::leer_carpeta(ruta, &mut |e| {
                match e {
                    // El árbol guarda la longitud en 16 bits; ningún sistema llega.
                    Ok(e) if e.nombre.len() > usize::from(u16::MAX) => {
                        self.anotar(ruta, &io::Error::other("nombre demasiado largo"));
                    }
                    Ok(e) => entradas.push((e, 0)),
                    // Un archivo que desaparece mientras se lista ya no ocupa nada.
                    Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                    Err(e) => {
                        incompleta = true;
                        self.anotar(ruta, &e);
                    }
                }
                let sigue = self.control.seguir();
                incompleta |= !sigue;
                sigue
            });
            if let Err(e) = r {
                incompleta = true;
                self.anotar(ruta, &e);
            }
        }
        for (e, m) in &mut entradas {
            // También se puede montar un solo archivo, como hacen los contenedores.
            if !self.montajes.is_empty() && self.montajes.contains(&ruta.join(&e.nombre)) {
                *m |= marca::OTRO_VOLUMEN;
                // Su tamaño pertenece al otro volumen.
                e.en_disco = 0;
                e.logico = 0;
                e.enlaces = Some(1);
            }
            if e.tipo == Tipo::Carpeta && so::es_paquete(&e.nombre) {
                *m |= marca::PAQUETE;
            }
        }
        let primero = {
            let mut a = cerrojo(&self.arbol);
            if incompleta {
                a.marcar(indice, marca::INCOMPLETA);
            }
            a.anadir(indice, &entradas)
        };
        if !entradas.is_empty() {
            cerrojo(&self.primero).get_or_insert_with(|| self.inicio.elapsed());
        }
        ruta.clone_into(&mut cerrojo(&self.zona));
        (primero..)
            .zip(entradas)
            // Listar una carpeta que está en la nube la descargaría.
            .filter(|(_, (e, m))| {
                e.tipo == Tipo::Carpeta && m & marca::OTRO_VOLUMEN == 0 && !e.en_nube
            })
            .map(|(i, (e, _))| (i, ruta.join(e.nombre)))
            .collect()
    }

    fn progreso(&self, a: &Arbol) -> Progreso {
        let t = a.ver(RAIZ).total;
        Progreso {
            elementos: t.archivos + t.carpetas,
            en_disco: t.en_disco,
            problemas: cerrojo(&self.problemas).len(),
            zona: cerrojo(&self.zona).clone(),
            tiempo: self.inicio.elapsed(),
        }
    }
}

/// Recorre desde `indice`. Devuelve el tiempo hasta las primeras entradas.
fn recorrer(
    arbol: &mut Arbol,
    problemas: &mut Vec<Problema>,
    montajes: &[PathBuf],
    desde: (Indice, PathBuf),
    opciones: &Opciones,
    control: &Control,
    avisar: &mut dyn FnMut(&Progreso, &Arbol),
) -> Duration {
    let e = Estado {
        zona: Mutex::new(desde.1.clone()),
        arbol: Mutex::new(arbol),
        problemas: Mutex::new(problemas),
        cola: Mutex::new(Cola {
            pendientes: vec![desde],
            vivas: 1,
        }),
        hay_trabajo: Condvar::new(),
        primero: Mutex::new(None),
        montajes: montajes.iter().cloned().collect(),
        control,
        inicio: Instant::now(),
    };
    std::thread::scope(|s| {
        let hilos: Vec<_> = (0..opciones.hilos.max(1))
            .map(|_| s.spawn(|| e.trabajar()))
            .collect();
        let mut ultimo = Instant::now();
        while !hilos.iter().all(std::thread::ScopedJoinHandle::is_finished) {
            std::thread::sleep(Duration::from_millis(5));
            if control.cancelado() {
                // Despierta a los hilos que esperan trabajo.
                drop(cerrojo(&e.cola));
                e.hay_trabajo.notify_all();
            } else if ultimo.elapsed() >= RITMO {
                let a = cerrojo(&e.arbol);
                avisar(&e.progreso(&a), &a);
                ultimo = Instant::now();
            }
        }
    });
    let mut a = cerrojo(&e.arbol);
    for (i, _) in cerrojo(&e.cola).pendientes.drain(..) {
        a.marcar(i, marca::INCOMPLETA);
    }
    a.cerrar();
    let primero = *cerrojo(&e.primero);
    primero.unwrap_or_else(|| e.inicio.elapsed())
}

pub(crate) fn analizar(
    ruta: &Path,
    opciones: &Opciones,
    control: &Control,
    avisar: &mut dyn FnMut(&Progreso, &Arbol),
) -> Result<Analisis, Error> {
    let inicio = Instant::now();
    let mut ruta = ruta.canonicalize()?;
    let mut e = so::describir(&ruta)?;
    if e.tipo == Tipo::Enlace {
        // En Windows, un volumen montado en una carpeta sigue siendo un punto de
        // reanálisis. La barra final entra en él; solo se hace con la raíz pedida.
        ruta.push("");
        e = so::describir(&ruta)?;
    }
    if e.tipo != Tipo::Carpeta {
        return Err(Error::NoEsCarpeta);
    }
    let mut problemas = Vec::new();
    let volumen = so::volumen(&ruta)?;
    let mut arbol = Arbol::nuevo(ruta.clone(), &e);
    let previo = inicio.elapsed();
    let primero = recorrer(
        &mut arbol,
        &mut problemas,
        &volumen.montajes,
        (RAIZ, ruta.clone()),
        opciones,
        control,
        avisar,
    );
    Ok(Analisis {
        arbol,
        volumen,
        // Se mide al final: es lo que se compara con la suma.
        espacio: so::espacio(&ruta).ok(),
        problemas,
        cancelado: control.cancelado(),
        primer_resultado: previo + primero,
        duracion: inicio.elapsed(),
    })
}

/// Quita del análisis lo que ya no está en el disco. No lee nada más.
pub(crate) fn quitar(a: &mut Analisis, nodos: &[Indice]) -> Vec<Vec<Indice>> {
    let r = a.arbol.quitar(nodos);
    a.arbol.cerrar();
    let raiz = a.arbol.raiz().to_owned();
    a.problemas.retain(|p| p.ruta.symlink_metadata().is_ok());
    a.espacio = so::espacio(&raiz).ok();
    r
}

pub(crate) fn reanalizar(
    a: &mut Analisis,
    carpeta: Indice,
    opciones: &Opciones,
    control: &Control,
    avisar: &mut dyn FnMut(&Progreso, &Arbol),
) -> Result<(), Error> {
    let inicio = Instant::now();
    let ruta = a.arbol.ruta(carpeta);
    let e = so::describir(&ruta)?;
    if e.tipo != Tipo::Carpeta || !a.arbol.ver(carpeta).es(marca::CARPETA) {
        return Err(Error::NoEsCarpeta);
    }
    a.arbol.vaciar(carpeta, &e);
    a.problemas.retain(|p| !p.ruta.starts_with(&ruta));
    recorrer(
        &mut a.arbol,
        &mut a.problemas,
        &a.volumen.montajes,
        (carpeta, ruta.clone()),
        opciones,
        control,
        avisar,
    );
    a.espacio = so::espacio(&ruta).ok();
    a.cancelado |= control.cancelado();
    a.duracion = inicio.elapsed();
    Ok(())
}
