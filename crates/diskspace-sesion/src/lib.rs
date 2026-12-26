//! Un análisis de principio a fin: escanea, identifica y responde preguntas.
//! La comparten la app y la terminal. Aquí solo se lee; lo que se retira pasa
//! siempre por `diskspace-clean`.
//!
//! La interfaz nunca envía rutas: elige una [`Ubicacion`] de la lista y luego
//! pregunta por identificadores de capas.

mod comparar;
mod copias;
mod informe;
mod limpieza;
mod producto;

pub use diskspace_classify::leer_tamano;
pub use diskspace_clean::Formato;
pub use limpieza::MAXIMO;

use diskspace_classify::{CATALOGO, Comprobador, Contexto, Modelo, SinComprobar};
use diskspace_clean::{Fallo, Taller};
use diskspace_core::MotivoLimpieza;
use diskspace_core::{
    Avance, Capa, Consulta, Disco, EstadoRegistro, EstadoSesion, Ficha, Pagina, Parcial, Resumen,
    Textos, TipoUbicacion, Ubicacion, ZonaVista, ruta_visible,
};
use diskspace_evidence::{Sistema, contexto};
use diskspace_platform::{SinFreno, describir, equipo};
use diskspace_scan::{Analisis, Clase, Control, Indice, Opciones, Progreso, analizar};
use diskspace_store::Silenciado;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, TryLockError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

static SERIE: AtomicU64 = AtomicU64::new(1);

/// Capas por testigo que se envían para dibujar.
const MAYORES: usize = 90;

struct Resultado {
    /// Distinto en cada análisis: un índice solo vale para el suyo.
    serie: u64,
    /// Con qué número se guardó para comparar.
    foto: Option<u32>,
    analisis: Analisis,
    modelo: Modelo,
    /// `None` si el análisis quedó a medias.
    sistema: Option<Sistema>,
    /// Cuándo se leyó el disco. No cambia hasta el próximo análisis.
    analizado: i64,
    /// El momento desde el que se cuentan las antigüedades.
    ahora: i64,
    /// Cuándo se miró quién usa cada cosa.
    mirado: Instant,
    /// Lo retirado desde este análisis, por si vuelve.
    quitados: HashMap<PathBuf, Vec<Indice>>,
    /// Donde la persona ha quitado el bloqueo. Vale para este análisis.
    liberados: Vec<PathBuf>,
}

/// Cómo se abre el registro de operaciones.
pub type Abrir = Box<dyn Fn(Contexto) -> Result<(Taller, EstadoRegistro), Fallo> + Send + Sync>;

/// Estado compartido entre la interfaz y el hilo que analiza.
pub struct Sesion {
    contexto: Contexto,
    resultado: Mutex<Option<Resultado>>,
    control: Mutex<Option<Arc<Control>>>,
    abrir: Abrir,
    taller: Mutex<Option<Taller>>,
    /// Lo que se contó al abrir el registro.
    registro: Mutex<Option<EstadoRegistro>>,
    parar: Arc<AtomicBool>,
    /// Lo que no hay que sugerir; `None` si aún no se ha leído.
    silencio: Mutex<Option<Vec<Silenciado>>>,
    /// Los últimos duplicados encontrados.
    copias: Mutex<Option<copias::Encontradas>>,
    parar_copias: AtomicBool,
}

fn cerrojo<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Default for Sesion {
    fn default() -> Self {
        Self::nueva()
    }
}

impl Sesion {
    /// Sesión para el usuario actual.
    #[must_use]
    pub fn nueva() -> Self {
        Self::con(
            contexto(),
            Box::new(|c| match equipo::datos_propios() {
                Some(d) => Taller::abrir(&d, c),
                None => Err(Fallo {
                    motivo: MotivoLimpieza::Otro,
                    detalle: Some("no encuentro la carpeta de datos".into()),
                }),
            }),
        )
    }

    /// Sesión con otro contexto, para pruebas.
    #[must_use]
    pub fn con(contexto: Contexto, abrir: Abrir) -> Self {
        Self {
            contexto,
            resultado: Mutex::new(None),
            control: Mutex::new(None),
            abrir,
            taller: Mutex::new(None),
            registro: Mutex::new(None),
            parar: Arc::default(),
            silencio: Mutex::new(None),
            copias: Mutex::new(None),
            parar_copias: AtomicBool::new(false),
        }
    }

    /// Sitios que se pueden analizar. El `id` es su posición más uno.
    #[must_use]
    pub fn ubicaciones(&self) -> Vec<Ubicacion> {
        lugares()
            .into_iter()
            .zip(1..)
            .map(|((tipo, r), id)| {
                let e = diskspace_platform::espacio(&r).ok();
                Ubicacion {
                    id,
                    tipo,
                    ruta: ruta_visible(&r),
                    total: e.map_or(0, |e| e.total),
                    libre: e.map_or(0, |e| e.disponible),
                }
            })
            .collect()
    }

    /// Analiza una ubicación de la lista.
    ///
    /// # Errors
    /// Si no existe, no se puede leer o ya hay un análisis en marcha.
    pub fn analizar_ubicacion(
        &self,
        id: u32,
        avisar: &mut dyn FnMut(Parcial),
    ) -> Result<Resumen, String> {
        let lugares = lugares();
        let (_, ruta) = (id as usize)
            .checked_sub(1)
            .and_then(|i| lugares.get(i))
            .ok_or("ubicación desconocida")?;
        let r = self.analizar(ruta, avisar)?;
        self.recordar();
        Ok(r)
    }

    /// Analiza una ruta. Si falla, se conserva el resultado anterior.
    ///
    /// # Errors
    /// Si no existe, no se puede leer o ya hay un análisis en marcha.
    pub fn analizar(
        &self,
        ruta: &Path,
        avisar: &mut dyn FnMut(Parcial),
    ) -> Result<Resumen, String> {
        let control = Arc::new(Control::default());
        {
            let mut c = cerrojo(&self.control);
            if c.is_some() {
                return Err("ya hay un análisis en marcha".into());
            }
            *c = Some(Arc::clone(&control));
        }
        let _rapido = SinFreno::pedir();
        let r = self.recorrer(ruta, &control, avisar);
        *cerrojo(&self.control) = None;
        r
    }

    /// Ejecuta `f` solo si no hay ningún análisis ni limpieza, y no deja que
    /// empiece otra limpieza hasta que acabe. Devuelve `None` si no era el momento.
    pub fn en_reposo<T>(&self, f: impl FnOnce() -> T) -> Option<T> {
        if cerrojo(&self.control).is_some() {
            return None;
        }
        let _taller = match self.taller.try_lock() {
            Ok(g) => g,
            Err(TryLockError::Poisoned(e)) => e.into_inner(),
            Err(TryLockError::WouldBlock) => return None,
        };
        Some(f())
    }

    fn recorrer(
        &self,
        ruta: &Path,
        control: &Control,
        avisar: &mut dyn FnMut(Parcial),
    ) -> Result<Resumen, String> {
        let volumen = |r: &Path| describir(r).ok().map(|e| e.id.volumen);
        let antes = volumen(ruta);
        let mut dibujado = Instant::now();
        let mut espera = Duration::from_millis(400);
        let mut era_pausa = false;
        let mut analisis = analizar(ruta, &Opciones::default(), control, &mut |p, a| {
            let pausado = control.pausado();
            // En pausa no cambia nada: basta con decirlo una vez.
            if pausado && era_pausa {
                return;
            }
            era_pausa = pausado;
            let zonas = (dibujado.elapsed() >= espera).then(|| {
                let t = Instant::now();
                let z = Modelo::nuevo(
                    a,
                    &self.contexto,
                    &CATALOGO,
                    &SinComprobar,
                    segundos(),
                    true,
                )
                .resumen(MAYORES);
                // Dibujar detiene la lectura: se le dedica menos de una décima parte del tiempo.
                espera = (t.elapsed() * 10).max(Duration::from_millis(700));
                dibujado = Instant::now();
                z
            });
            avisar(Parcial {
                estado: if pausado {
                    EstadoSesion::Pausada
                } else {
                    EstadoSesion::Analizando
                },
                avance: avance(p),
                zonas,
            });
        })
        .map_err(|e| e.to_string())?;
        // Sin el disco delante, lo leído es solo una parte y no se comprueba nada.
        let desconectado = volumen(ruta).is_none_or(|v| antes != Some(v));
        analisis.cancelado |= desconectado;
        let t = analisis.arbol.ver(diskspace_scan::RAIZ).total;
        let fin = Avance {
            elementos: t.archivos + t.carpetas,
            en_disco: t.en_disco,
            problemas: u32::try_from(analisis.problemas.len()).unwrap_or(u32::MAX),
            zona: String::new(),
            milisegundos: u32::try_from(analisis.duracion.as_millis()).unwrap_or(u32::MAX),
        };
        avisar(Parcial {
            estado: EstadoSesion::Comprobando,
            avance: fin.clone(),
            zonas: None,
        });
        // A medias no se comprueba nada: así nada se da por listo.
        let sistema = (!analisis.cancelado).then(|| Sistema::tomar(&analisis.arbol));
        let ahora = segundos();
        let mut modelo = Modelo::nuevo(
            &analisis.arbol,
            &self.contexto,
            &CATALOGO,
            comprobador(sistema.as_ref()),
            ahora,
            analisis.es_maximo(),
        );
        modelo.ignorar(&analisis.arbol, &self.nodos_ignorados(&analisis.arbol));
        let sin_permiso = analisis
            .problemas
            .iter()
            .filter(|p| p.clase == Clase::SinPermiso)
            .count();
        let resumen = Resumen {
            cancelado: analisis.cancelado,
            desconectado,
            problemas: fin.problemas,
            sin_permiso: u32::try_from(sin_permiso).unwrap_or(u32::MAX),
            ejemplos: analisis
                .problemas
                .iter()
                .take(20)
                .map(|p| ruta_visible(&p.ruta))
                .collect(),
            avance: fin,
        };
        *cerrojo(&self.resultado) = Some(Resultado {
            serie: SERIE.fetch_add(1, Ordering::Relaxed),
            foto: None,
            analisis,
            modelo,
            sistema,
            analizado: ahora,
            ahora,
            mirado: Instant::now(),
            quitados: HashMap::new(),
            liberados: Vec::new(),
        });
        Ok(resumen)
    }

    /// Detiene el análisis en marcha y se queda con lo leído.
    pub fn cancelar(&self) {
        if let Some(c) = cerrojo(&self.control).as_ref() {
            c.cancelar();
        }
    }

    /// Pausa o reanuda.
    pub fn pausar(&self, si: bool) {
        if let Some(c) = cerrojo(&self.control).as_ref() {
            c.pausar(si);
        }
    }

    fn con_resultado<T>(&self, f: impl FnOnce(&mut Resultado) -> Option<T>) -> Option<T> {
        cerrojo(&self.resultado).as_mut().and_then(f)
    }

    /// Cifras del volumen analizado.
    #[must_use]
    pub fn disco(&self) -> Option<Disco> {
        self.con_resultado(|r| {
            let e = r.analisis.espacio?;
            let nombre = ruta_visible(r.analisis.arbol.raiz());
            Some(Disco {
                nombre: Textos {
                    es: nombre.clone(),
                    en: nombre,
                },
                total: e.total,
                libre: e.total.saturating_sub(e.usado),
                no_accesible: r
                    .analisis
                    .diferencia()
                    .and_then(|d| u64::try_from(d).ok())
                    .unwrap_or(0),
                analizado: r.analizado * 1000,
            })
        })
    }

    /// Testigos con sus capas mayores.
    #[must_use]
    pub fn resumen(&self) -> Vec<ZonaVista> {
        self.con_resultado(|r| Some(r.modelo.resumen(MAYORES)))
            .unwrap_or_default()
    }

    /// Una página del contenido de una capa.
    #[must_use]
    pub fn hijos(&self, id: u32, q: &Consulta) -> Pagina {
        self.con_resultado(|r| Some(r.modelo.hijos(&r.analisis.arbol, &self.contexto, id, q)))
            .unwrap_or(Pagina {
                total: 0,
                capas: Vec::new(),
            })
    }

    /// Ficha de una capa.
    #[must_use]
    pub fn ficha(&self, id: u32) -> Option<Ficha> {
        self.con_resultado(|r| {
            let mut f = r.modelo.ficha(
                &r.analisis.arbol,
                &self.contexto,
                &CATALOGO,
                comprobador(r.sistema.as_ref()),
                id,
            )?;
            f.evidencias.extend(self.evidencia_de_copia(r, id));
            Some(f)
        })
    }

    /// Lo que se puede retirar sin decidir.
    #[must_use]
    pub fn propuesta(&self) -> Vec<Capa> {
        self.con_resultado(|r| Some(r.modelo.propuesta()))
            .unwrap_or_default()
    }

    /// Capa y ficha de una ruta ya analizada.
    #[must_use]
    pub fn explicar(&self, ruta: &Path) -> Option<(Capa, Ficha)> {
        self.con_resultado(|r| {
            let a = &r.analisis.arbol;
            let i = a.buscar(ruta)?;
            let capa = r.modelo.de_nodo(a, &self.contexto, i)?;
            let ficha = r.modelo.ficha(
                a,
                &self.contexto,
                &CATALOGO,
                comprobador(r.sistema.as_ref()),
                capa.id,
            )?;
            Some((capa, ficha))
        })
    }
}

fn comprobador(s: Option<&Sistema>) -> &dyn Comprobador {
    s.map_or(&SinComprobar, |s| s)
}

fn lugares() -> Vec<(TipoUbicacion, PathBuf)> {
    let casa = equipo::personal().map(|p| (TipoUbicacion::Personal, p));
    casa.into_iter()
        .chain(
            equipo::volumenes()
                .into_iter()
                .map(|p| (TipoUbicacion::Volumen, p)),
        )
        .collect()
}

fn avance(p: &Progreso) -> Avance {
    Avance {
        elementos: p.elementos,
        en_disco: p.en_disco,
        problemas: u32::try_from(p.problemas).unwrap_or(u32::MAX),
        zona: ruta_visible(&p.zona),
        milisegundos: u32::try_from(p.tiempo.as_millis()).unwrap_or(u32::MAX),
    }
}

fn segundos() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|d| i64::try_from(d.as_secs()).ok())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use diskspace_classify::So;
    use diskspace_core::Orden;
    use diskspace_pruebas::{Caja, sintetico};

    fn sin_registro() -> Abrir {
        Box::new(|_| {
            Err(Fallo {
                motivo: MotivoLimpieza::DiscoLleno,
                detalle: None,
            })
        })
    }

    #[test]
    fn un_analisis_completo_y_otro_cancelado() {
        let c = Caja::nueva().unwrap();
        c.carpeta("ana").unwrap();
        sintetico(&c.ruta().join("ana/muchos"), 5000).unwrap();
        let casa = c.ruta().canonicalize().unwrap().join("ana");
        let s = Sesion::con(
            Contexto::habitual(So::actual(), &casa.to_string_lossy()),
            sin_registro(),
        );
        assert!(s.disco().is_none() && s.ficha(1).is_none() && s.resumen().is_empty());
        let mut estados = Vec::new();
        let r = s.analizar(&casa, &mut |p| estados.push(p.estado)).unwrap();
        assert!(!r.cancelado && r.avance.elementos > 5000);
        assert_eq!(estados.last(), Some(&EstadoSesion::Comprobando));
        assert!(s.disco().unwrap().total > 0);
        let q = Consulta {
            orden: Orden::EnDisco,
            desc: true,
            desde: 0,
            cuantos: 10,
            veredicto: None,
        };
        let p = s.hijos(0, &q);
        assert_eq!((p.total, p.capas[0].elementos), (1, 5000));
        let (capa, ficha) = s.explicar(&casa.join("muchos")).unwrap();
        assert_eq!(capa.id, p.capas[0].id);
        assert!(ficha.que_es.es.starts_with("No lo sé"));

        // Un fallo no pierde lo que ya había, y se puede volver a empezar.
        assert!(s.analizar(&casa.join("nada"), &mut |_| {}).is_err());
        assert!(
            s.analizar_ubicacion(0, &mut |_| {}).is_err()
                && s.analizar_ubicacion(9999, &mut |_| {}).is_err()
        );
        assert_eq!(s.hijos(0, &q).total, 1);
        // Sin registro se puede mirar, no retirar.
        assert!(s.registro().fallo.is_some());
        assert!(s.planificar(&[capa.id]).is_err() && s.historial().is_err());
    }

    #[test]
    fn la_pausa_se_avisa_una_vez_y_se_puede_cancelar() {
        let c = Caja::nueva().unwrap();
        sintetico(&c.ruta().join("m"), 20_000).unwrap();
        let s = Sesion::con(
            Contexto::habitual(So::actual(), &c.ruta().to_string_lossy()),
            sin_registro(),
        );
        std::thread::scope(|h| {
            let t = h.spawn(|| {
                let mut pausas = 0;
                let r = s
                    .analizar(c.ruta(), &mut |p| {
                        pausas += u32::from(p.estado == EstadoSesion::Pausada)
                    })
                    .unwrap();
                (r, pausas)
            });
            while cerrojo(&s.control).is_none() {
                std::thread::yield_now();
            }
            s.pausar(true);
            std::thread::sleep(Duration::from_millis(400));
            assert_eq!(
                s.analizar(c.ruta(), &mut |_| {}).unwrap_err(),
                "ya hay un análisis en marcha"
            );
            assert!(s.en_reposo(|| ()).is_none(), "analizando no se actualiza");
            s.cancelar();
            let (r, pausas) = t.join().unwrap();
            assert!(r.cancelado);
            assert!(s.propuesta().is_empty());
            assert_eq!(pausas, 1);
        });
        let limpiando = cerrojo(&s.taller);
        assert!(s.en_reposo(|| ()).is_none(), "limpiando no se actualiza");
        drop(limpiando);
        // Mientras se instala, una limpieza tiene que esperar.
        assert_eq!(s.en_reposo(|| s.taller.try_lock().is_err()), Some(true));
    }
}
