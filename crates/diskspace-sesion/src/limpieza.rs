//! Retirar, deshacer y recordar, sobre un análisis ya hecho.

use crate::{Resultado, Sesion, cerrojo, comprobador, segundos};
use diskspace_classify::{CATALOGO, Modelo};
use diskspace_clean::{Candidato, Fallo, Formato, Taller};
use diskspace_core::{
    AvanceOperacion, EstadoRegistro, Ficha, Liberacion, ModoLimpieza, MotivoLimpieza as M,
    Operacion, Plan, Programa, Rechazo, Veredicto, nombre_visible, ruta_visible,
};
use diskspace_evidence::Sistema;
use diskspace_platform::{Procesos, Quien, equipo, pedir_cierre};
use diskspace_scan::{Control, Opciones, marca};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

/// Lo que se espera a que un programa se cierre: puede estar guardando.
const ESPERA_CIERRE: Duration = Duration::from_secs(8);

/// Más elementos no se pueden revisar de verdad.
pub const MAXIMO: usize = 2000;

pub(crate) type R<T> = Result<T, Rechazo>;

pub(crate) fn rechazo(detalle: impl ToString) -> Rechazo {
    Rechazo {
        motivo: M::Otro,
        detalle: Some(detalle.to_string()),
    }
}

/// Quién usa cada cosa cambia: se vuelve a mirar si ya hace un rato.
pub(crate) fn refrescar(r: &mut Resultado) {
    if r.sistema.is_some() && r.mirado.elapsed() > Duration::from_secs(30) {
        r.sistema = Some(Sistema::tomar(&r.analisis.arbol));
        r.mirado = Instant::now();
    }
}

/// Dónde se guardan los informes.
pub(crate) fn descargas() -> R<PathBuf> {
    let casa = equipo::personal();
    equipo::conocidas()
        .into_iter()
        .find(|c| c.0 == "descargas")
        .map(|c| c.1)
        .into_iter()
        .chain(casa.iter().map(|c| c.join("Downloads")))
        .chain(casa.clone())
        .find(|c| c.is_dir())
        .ok_or_else(|| rechazo("no encuentro dónde guardarlo"))
}

fn fecha(m: &std::fs::Metadata) -> i64 {
    m.modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(0))
}

impl Sesion {
    /// Abre el registro la primera vez y cuenta qué ha encontrado.
    #[must_use]
    pub fn registro(&self) -> EstadoRegistro {
        let mut visto = cerrojo(&self.registro);
        if let Some(e) = visto.as_ref() {
            return e.clone();
        }
        let abierto = (self.abrir)(self.contexto.clone());
        let e = match abierto {
            Ok((t, e)) => {
                *cerrojo(&self.taller) = Some(t);
                e
            }
            Err(f) => EstadoRegistro {
                fallo: Some(f.to_string()),
                ..EstadoRegistro::default()
            },
        };
        *visto = Some(e.clone());
        e
    }

    pub(crate) fn con_taller<T>(&self, f: impl FnOnce(&mut Taller) -> Result<T, Fallo>) -> R<T> {
        let e = self.registro();
        match cerrojo(&self.taller).as_mut() {
            Some(t) => Ok(f(t)?),
            None => Err(rechazo(e.fallo.unwrap_or_default())),
        }
    }

    /// Prepara un plan con estas capas. No cambia nada en el disco.
    ///
    /// # Errors
    /// Si no hay análisis, son demasiadas cosas o no se puede guardar.
    pub fn planificar(&self, ids: &[u32]) -> R<Plan> {
        let candidatos = {
            let mut g = cerrojo(&self.resultado);
            let r = g
                .as_mut()
                .ok_or_else(|| rechazo("no hay ningún análisis"))?;
            refrescar(r);
            let a = &r.analisis.arbol;
            let lista = r
                .modelo
                .objetivos(a, &self.contexto, ids, MAXIMO)
                .ok_or_else(|| {
                    rechazo(format!(
                        "son más de {MAXIMO} elementos: elige menos cosas a la vez"
                    ))
                })?;
            lista
                .into_iter()
                .filter_map(|id| self.candidato(r, id))
                .collect::<Vec<_>>()
        };
        if candidatos.is_empty() {
            return Err(rechazo("no hay nada elegido"));
        }
        self.con_taller(|t| t.planificar(candidatos))
    }

    /// Quita el bloqueo por uso o dependencias de una capa, hasta el próximo análisis.
    /// A los programas de `cerrar` les pide antes que se cierren y les da unos
    /// segundos. Mientras alguno la tenga abierta, no se desbloquea.
    ///
    /// # Errors
    /// Si la capa no existe o no se puede desbloquear.
    pub fn liberar(&self, id: u32, cerrar: &[u32]) -> R<Liberacion> {
        let mut abiertos = self.quienes(id)?;
        let pedir: Vec<Quien> = abiertos
            .iter()
            .filter(|q| q.cerrable && cerrar.contains(&q.pid))
            .cloned()
            .collect();
        if !pedir.is_empty() {
            pedir_cierre(&pedir);
            let fin = Instant::now() + ESPERA_CIERRE;
            while !abiertos.is_empty() && Instant::now() < fin {
                std::thread::sleep(Duration::from_millis(300));
                abiertos = self.quienes(id)?;
            }
        }
        if !abiertos.is_empty() {
            return Ok(Liberacion {
                liberada: false,
                abiertos: abiertos
                    .into_iter()
                    .map(|q| Programa {
                        id: q.pid,
                        nombre: nombre_visible(q.nombre.as_ref()),
                        cerrable: q.cerrable,
                    })
                    .collect(),
            });
        }
        let mut g = cerrojo(&self.resultado);
        let r = g
            .as_mut()
            .ok_or_else(|| rechazo("no hay ningún análisis"))?;
        r.sistema = Some(Sistema::tomar(&r.analisis.arbol));
        r.mirado = Instant::now();
        for i in r.modelo.nodos(id) {
            let p = r.analisis.arbol.ruta(i);
            if !r.liberados.contains(&p) {
                r.liberados.push(p);
            }
        }
        self.rehacer(r);
        // Un grupo cambia de número al cambiar de veredicto: basta con sus partes.
        let liberada = r
            .modelo
            .capa(&r.analisis.arbol, &self.contexto, id)
            .is_none_or(|c| c.veredicto < Veredicto::EnUso);
        Ok(Liberacion {
            liberada,
            abiertos: Vec::new(),
        })
    }

    /// Quién tiene abierta ahora mismo una capa que está en uso.
    fn quienes(&self, id: u32) -> R<Vec<Quien>> {
        let g = cerrojo(&self.resultado);
        let r = g
            .as_ref()
            .ok_or_else(|| rechazo("no hay ningún análisis"))?;
        let a = &r.analisis.arbol;
        let nodos = r.modelo.nodos(id);
        // Si el análisis quedó a medias no se comprobó nada: no hay qué desbloquear.
        let (false, Some(_)) = (nodos.is_empty(), &r.sistema) else {
            return Err(rechazo("eso no se puede desbloquear"));
        };
        if r.modelo
            .capa(a, &self.contexto, id)
            .is_none_or(|c| c.veredicto == Veredicto::Protegido)
        {
            return Err(Rechazo {
                motivo: M::Protegido,
                detalle: None,
            });
        }
        let procesos = Procesos::tomar();
        let mut v: Vec<Quien> = Vec::new();
        for i in nodos {
            for q in diskspace_evidence::quienes(&procesos, a, i) {
                if !v.contains(&q) {
                    v.push(q);
                }
            }
        }
        Ok(v)
    }

    pub(crate) fn candidato(&self, r: &Resultado, id: u32) -> Option<Candidato> {
        let a = &r.analisis.arbol;
        let comp = comprobador(r.sistema.as_ref());
        let capa = r.modelo.capa(a, &self.contexto, id)?;
        let f: Ficha = r.modelo.ficha(a, &self.contexto, &CATALOGO, comp, id)?;
        Some(Candidato {
            ruta: a.ruta(r.modelo.nodo(id)?),
            nombre: capa.nombre,
            categoria: capa.categoria,
            veredicto: f.veredicto,
            evidencias: f.evidencias,
            si_se_borra: f.si_se_borra,
            recuperar: f.recuperar,
            herramienta: f.herramienta,
            es_maximo: capa.recuperable_es_maximo,
            testigos: Vec::new(),
        })
    }

    /// Un plan guardado que aún no se ha usado.
    ///
    /// # Errors
    /// Si no existe.
    pub fn plan(&self, id: u32) -> R<Plan> {
        self.con_taller(|t| t.plan(id))
    }

    /// Ejecuta un plan revisado y actualiza el análisis. `personales` permite borrar
    /// para siempre varias cosas de la persona a la vez.
    ///
    /// # Errors
    /// Los de [`Taller::ejecutar_con`].
    pub fn ejecutar(
        &self,
        plan: u32,
        modo: ModoLimpieza,
        elegidos: &[u32],
        personales: bool,
        avisar: &mut dyn FnMut(AvanceOperacion),
    ) -> R<Operacion> {
        self.parar.store(false, Ordering::Relaxed);
        let (o, rutas) = self.con_taller(|t| {
            let o = t.ejecutar_con(plan, modo, elegidos, personales, &self.parar, avisar)?;
            let r = t.rutas(elegidos)?;
            Ok((o, r))
        })?;
        self.actualizar(&rutas);
        Ok(o)
    }

    /// Devuelve cosas de la papelera a su sitio y actualiza el análisis.
    ///
    /// # Errors
    /// Los de [`Taller::restaurar`].
    pub fn restaurar(
        &self,
        ids: &[u32],
        otro_nombre: bool,
        avisar: &mut dyn FnMut(AvanceOperacion),
    ) -> R<Vec<Operacion>> {
        self.sobre(ids, |t| t.restaurar(ids, otro_nombre, &self.parar, avisar))
    }

    /// Borra para siempre lo que Diskspace envió a la papelera.
    ///
    /// # Errors
    /// Los de [`Taller::vaciar`].
    pub fn vaciar(
        &self,
        ids: &[u32],
        avisar: &mut dyn FnMut(AvanceOperacion),
    ) -> R<Vec<Operacion>> {
        self.sobre(ids, |t| t.vaciar(ids, &self.parar, avisar))
    }

    fn sobre(
        &self,
        ids: &[u32],
        f: impl FnOnce(&mut Taller) -> Result<Vec<Operacion>, Fallo>,
    ) -> R<Vec<Operacion>> {
        self.parar.store(false, Ordering::Relaxed);
        let (o, rutas) = self.con_taller(|t| {
            let mut r = t.rutas(ids)?;
            let o = f(t)?;
            r.extend(t.rutas(ids)?);
            Ok((o, r))
        })?;
        self.actualizar(&rutas);
        Ok(o)
    }

    /// Detiene la operación en marcha antes del siguiente elemento.
    pub fn detener(&self) {
        self.parar.store(true, Ordering::Relaxed);
    }

    /// Operaciones hechas, de la más reciente a la más antigua.
    ///
    /// # Errors
    /// Si no se puede leer el registro.
    pub fn historial(&self) -> R<Vec<Operacion>> {
        self.con_taller(|t| t.historial())
    }

    /// Guarda el historial en Descargas y devuelve la ruta para mostrarla.
    ///
    /// # Errors
    /// Si no se puede leer el registro o escribir el archivo.
    pub fn exportar(&self, f: Formato) -> R<String> {
        let carpeta = descargas()?;
        self.con_taller(|t| t.exportar(&carpeta, f))
            .map(|p| ruta_visible(&p))
    }

    /// Pone el análisis al día con lo que ha cambiado, sin releer el disco entero.
    fn actualizar(&self, rutas: &[PathBuf]) {
        let mut g = cerrojo(&self.resultado);
        let Some(r) = g.as_mut() else { return };
        let Resultado {
            analisis,
            sistema,
            quitados,
            ..
        } = r;
        let mut quitar = Vec::new();
        let mut releer: Vec<PathBuf> = Vec::new();
        let mut ha_vuelto = false;
        let rutas: BTreeSet<&PathBuf> = rutas.iter().collect();
        for p in rutas {
            let nodo = analisis.arbol.buscar(p);
            match (nodo, p.symlink_metadata().ok()) {
                (Some(i), None) => quitar.push((p, i)),
                (None, None) => {}
                (_, Some(m)) => {
                    // Si ha vuelto tal como estaba, ya se sabe lo que contiene.
                    if let Some(nodos) = quitados.remove(p).filter(|_| nodo.is_none())
                        && nodos.first().is_some_and(|i| {
                            let v = analisis.arbol.ver(*i);
                            v.modificado == fecha(&m)
                                && (m.is_dir() == v.es(marca::CARPETA))
                                && (m.is_dir() || m.len() == v.total.logico)
                        })
                        && diskspace_scan::revivir(analisis, &nodos)
                    {
                        ha_vuelto = true;
                        continue;
                    }
                    // Si no, se lee otra vez la carpeta más cercana conocida.
                    releer.extend(
                        p.ancestors()
                            .skip(1)
                            .find(|m| analisis.arbol.buscar(m).is_some())
                            .map(Path::to_owned),
                    );
                }
            }
        }
        if quitar.is_empty() && releer.is_empty() && !ha_vuelto {
            return;
        }
        let nodos: Vec<_> = quitar.iter().map(|q| q.1).collect();
        for ((p, _), n) in quitar.iter().zip(diskspace_scan::quitar(analisis, &nodos)) {
            quitados.insert((*p).clone(), n);
        }
        releer.sort();
        releer.dedup_by(|b, a| b.starts_with(a));
        for p in releer {
            if let Some(i) = analisis.arbol.buscar(&p) {
                // Si falla, esa carpeta ha desaparecido: se verá en el próximo análisis.
                let _ = diskspace_scan::reanalizar(
                    analisis,
                    i,
                    &Opciones::default(),
                    &Control::default(),
                    &mut |_, _| {},
                );
            }
        }
        if sistema.is_some() {
            *sistema = Some(Sistema::tomar(&analisis.arbol));
            r.mirado = Instant::now();
        }
        self.rehacer(r);
    }

    /// Vuelve a clasificar lo ya leído.
    fn rehacer(&self, r: &mut Resultado) {
        r.ahora = segundos();
        let liberados: Vec<_> = r
            .liberados
            .iter()
            .filter_map(|p| r.analisis.arbol.buscar(p))
            .collect();
        r.modelo = Modelo::con_liberados(
            &r.analisis.arbol,
            &self.contexto,
            &CATALOGO,
            comprobador(r.sistema.as_ref()),
            r.ahora,
            r.analisis.es_maximo(),
            &liberados,
        );
        let n = self.nodos_ignorados(&r.analisis.arbol);
        r.modelo.ignorar(&r.analisis.arbol, &n);
    }
}

#[cfg(all(test, any(target_os = "linux", windows)))]
pub(crate) mod tests;
