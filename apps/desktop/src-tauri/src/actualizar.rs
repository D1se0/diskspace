//! Buscar e instalar versiones nuevas. Es lo único que usa la red.
//!
//! La interfaz pide «busca» e «instala»: no elige direcciones ni archivos.
//! La dirección y la clave pública se fijan al compilar.

use diskspace_core::{AvanceDescarga, FalloActualizacion, MotivoActualizacion, Novedad, Version};
use diskspace_sesion::Sesion;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tauri::{AppHandle, State, async_runtime::Mutex, ipc::Channel};
use tauri_plugin_updater::{Error, Update, UpdaterExt};

/// Las notas vienen de la red: se corta lo que no es razonable.
const NOTAS: usize = 4_000;

/// La versión encontrada, y sus bytes si ya se descargaron y comprobaron.
#[derive(Default)]
pub struct Pendiente(Mutex<Option<(Update, Option<Vec<u8>>)>>);

fn fallo(motivo: MotivoActualizacion, detalle: impl ToString) -> FalloActualizacion {
    FalloActualizacion {
        motivo,
        detalle: Some(detalle.to_string()),
    }
}

fn motivo(e: &Error) -> MotivoActualizacion {
    match e {
        Error::Minisign(_)
        | Error::Base64(_)
        | Error::SignatureUtf8(_)
        | Error::MissingSignedVersion
        | Error::SignedVersionMismatch { .. } => MotivoActualizacion::Firma,
        _ => MotivoActualizacion::Red,
    }
}

#[tauri::command]
pub fn version(app: AppHandle) -> Version {
    let c = app.config();
    let direcciones = c.plugins.0.get("updater").and_then(|u| u.get("endpoints"));
    let hay = direcciones
        .and_then(|e| e.as_array())
        .is_some_and(|e| !e.is_empty());
    Version {
        actual: app.package_info().version.to_string(),
        actualizable: hay && tauri::utils::platform::bundle_type().is_some(),
    }
}

#[tauri::command]
pub async fn buscar_actualizacion(
    app: AppHandle,
    pendiente: State<'_, Pendiente>,
) -> Result<Option<Novedad>, FalloActualizacion> {
    let encontrada = async {
        app.updater_builder()
            .timeout(Duration::from_secs(20))
            .build()?
            .check()
            .await
    }
    .await
    .map_err(|e| fallo(motivo(&e), e))?;
    let Some(mut u) = encontrada else {
        return Ok(None);
    };
    // El límite es para la consulta; una descarga lenta es legítima.
    u.timeout = None;
    let novedad = Novedad {
        version: u.version.clone(),
        notas: u.body.as_ref().map(|n| n.chars().take(NOTAS).collect()),
    };
    let mut p = pendiente.0.lock().await;
    if p.as_ref().is_none_or(|(v, _)| v.signature != u.signature) {
        *p = Some((u, None));
    }
    Ok(Some(novedad))
}

/// Descarga, comprueba la firma, instala y reinicia. Si hay una limpieza en
/// marcha no instala, y lo descargado queda listo para el siguiente intento.
#[tauri::command]
pub async fn instalar_actualizacion(
    app: AppHandle,
    s: State<'_, Arc<Sesion>>,
    pendiente: State<'_, Pendiente>,
    avisos: Channel<AvanceDescarga>,
) -> Result<(), FalloActualizacion> {
    let Ok(mut p) = pendiente.0.try_lock() else {
        return Err(fallo(
            MotivoActualizacion::Ocupado,
            "ya se está descargando",
        ));
    };
    let Some((u, bytes)) = p.as_mut() else {
        return Err(fallo(
            MotivoActualizacion::Red,
            "no hay ninguna versión nueva",
        ));
    };
    if bytes.is_none() {
        let (mut van, mut ultimo) = (0, None::<Instant>);
        let trozo = |n: usize, total| {
            van += n as u64;
            if ultimo.is_none_or(|t| t.elapsed() >= Duration::from_millis(100)) {
                ultimo = Some(Instant::now());
                drop(avisos.send(AvanceDescarga { bytes: van, total }));
            }
        };
        // `download` solo devuelve los bytes si la firma es buena.
        let b = u.download(trozo, || ()).await;
        *bytes = Some(b.map_err(|e| fallo(motivo(&e), e))?);
    }
    let (u, bytes) = (u.clone(), bytes.clone().unwrap_or_default());
    let s = Arc::clone(&s);
    tauri::async_runtime::spawn_blocking(move || {
        let hecho = s.en_reposo(|| {
            u.install(&bytes)
                .map_err(|e| fallo(MotivoActualizacion::Instalar, e))?;
            app.restart()
        });
        hecho.unwrap_or(Err(FalloActualizacion {
            motivo: MotivoActualizacion::Ocupado,
            detalle: None,
        }))
    })
    .await
    .map_err(|e| fallo(MotivoActualizacion::Instalar, e))?
}
