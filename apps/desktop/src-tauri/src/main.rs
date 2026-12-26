//! Carcasa de escritorio. La interfaz solo puede pedir lo que hay aquí, y
//! siempre por identificador: ninguna orden acepta una ruta.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod actualizar;

use diskspace_core::{
    AvanceCopias, AvanceOperacion, Busqueda, Capa, Comparacion, Consulta, Copias, Disco,
    EstadoRegistro, Ficha, FormatoInforme, Foto, Ignorado, Liberacion, ModoLimpieza,
    MotivoLimpieza, Operacion, Pagina, Parcial, Plan, Proyecto, Rechazo, Resultados, Resumen,
    Reunion, Ubicacion, ZonaVista,
};
use diskspace_sesion::{Formato, Sesion};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{State, ipc::Channel};

type S<'a> = State<'a, Arc<Sesion>>;

#[tauri::command(async)]
fn ubicaciones(s: S<'_>) -> Vec<Ubicacion> {
    s.ubicaciones()
}

#[tauri::command]
async fn analizar(s: S<'_>, ubicacion: u32, avisos: Channel<Parcial>) -> Result<Resumen, String> {
    let s = Arc::clone(&s);
    // Si la ventana ya no escucha, el aviso se pierde y el análisis sigue.
    let tarea = move || s.analizar_ubicacion(ubicacion, &mut |p| drop(avisos.send(p)));
    tauri::async_runtime::spawn_blocking(tarea)
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
fn pausar(s: S<'_>, si: bool) {
    s.pausar(si);
}

#[tauri::command]
fn cancelar(s: S<'_>) {
    s.cancelar();
}

#[tauri::command(async)]
fn disco(s: S<'_>) -> Option<Disco> {
    s.disco()
}

#[tauri::command(async)]
fn zonas(s: S<'_>) -> Vec<ZonaVista> {
    s.resumen()
}

#[tauri::command(async)]
fn hijos(s: S<'_>, id: u32, consulta: Consulta) -> Pagina {
    s.hijos(id, &consulta)
}

#[tauri::command(async)]
fn ficha(s: S<'_>, id: u32) -> Option<Ficha> {
    s.ficha(id)
}

#[tauri::command(async)]
fn propuesta(s: S<'_>) -> Vec<Capa> {
    s.propuesta()
}

/// Hace el trabajo fuera del hilo de la ventana.
async fn aparte<T: Send + 'static>(
    s: &S<'_>,
    f: impl FnOnce(&Sesion) -> Result<T, Rechazo> + Send + 'static,
) -> Result<T, Rechazo> {
    let s = Arc::clone(s);
    tauri::async_runtime::spawn_blocking(move || f(&s))
        .await
        .map_err(|e| Rechazo {
            motivo: MotivoLimpieza::Otro,
            detalle: Some(e.to_string()),
        })?
}

/// Como mucho diez avisos por segundo.
fn espaciado(avisos: Channel<AvanceOperacion>) -> impl FnMut(AvanceOperacion) {
    let mut ultimo: Option<Instant> = None;
    move |a| {
        if ultimo.is_none_or(|u| u.elapsed() >= Duration::from_millis(100)) {
            ultimo = Some(Instant::now());
            drop(avisos.send(a));
        }
    }
}

#[tauri::command]
async fn registro(s: S<'_>) -> Result<EstadoRegistro, Rechazo> {
    aparte(&s, |s| Ok(s.registro())).await
}

#[tauri::command]
async fn planificar(s: S<'_>, ids: Vec<u32>) -> Result<Plan, Rechazo> {
    aparte(&s, move |s| s.planificar(&ids)).await
}

#[tauri::command]
async fn ejecutar(
    s: S<'_>,
    plan: u32,
    modo: ModoLimpieza,
    elegidos: Vec<u32>,
    personales: bool,
    avisos: Channel<AvanceOperacion>,
) -> Result<Operacion, Rechazo> {
    aparte(&s, move |s| {
        s.ejecutar(plan, modo, &elegidos, personales, &mut espaciado(avisos))
    })
    .await
}

#[tauri::command]
fn detener(s: S<'_>) {
    s.detener();
}

#[tauri::command]
async fn restaurar(
    s: S<'_>,
    ids: Vec<u32>,
    otro_nombre: bool,
    avisos: Channel<AvanceOperacion>,
) -> Result<Vec<Operacion>, Rechazo> {
    aparte(&s, move |s| {
        s.restaurar(&ids, otro_nombre, &mut espaciado(avisos))
    })
    .await
}

#[tauri::command]
async fn vaciar(
    s: S<'_>,
    ids: Vec<u32>,
    avisos: Channel<AvanceOperacion>,
) -> Result<Vec<Operacion>, Rechazo> {
    aparte(&s, move |s| s.vaciar(&ids, &mut espaciado(avisos))).await
}

#[tauri::command]
async fn historial(s: S<'_>) -> Result<Vec<Operacion>, Rechazo> {
    aparte(&s, Sesion::historial).await
}

#[tauri::command]
async fn exportar(s: S<'_>, csv: bool) -> Result<String, Rechazo> {
    let f = if csv { Formato::Csv } else { Formato::Json };
    aparte(&s, move |s| s.exportar(f)).await
}

#[tauri::command(async)]
fn reunir(s: S<'_>, objetivo: u64) -> Option<Reunion> {
    s.reunir(objetivo)
}

#[tauri::command(async)]
fn buscar(s: S<'_>, busqueda: Busqueda) -> Resultados {
    s.buscar(&busqueda)
}

#[tauri::command]
async fn buscar_copias(
    s: S<'_>,
    minimo: u64,
    avisos: Channel<AvanceCopias>,
) -> Result<Copias, Rechazo> {
    // Avisan varios hilos: como mucho diez veces por segundo entre todos.
    let ultimo = Mutex::new(None::<Instant>);
    aparte(&s, move |s| {
        s.buscar_copias(minimo, &|a| {
            let Ok(mut u) = ultimo.try_lock() else { return };
            if u.is_none_or(|u| u.elapsed() >= Duration::from_millis(100)) {
                *u = Some(Instant::now());
                drop(avisos.send(a));
            }
        })
    })
    .await
}

#[tauri::command]
fn cancelar_copias(s: S<'_>) {
    s.cancelar_copias();
}

#[tauri::command(async)]
fn copias(s: S<'_>) -> Option<Copias> {
    s.copias()
}

#[tauri::command]
async fn planificar_copias(s: S<'_>, ids: Vec<u32>) -> Result<Plan, Rechazo> {
    aparte(&s, move |s| s.planificar_copias(&ids)).await
}

#[tauri::command(async)]
fn proyectos(s: S<'_>) -> Vec<Proyecto> {
    s.proyectos()
}

#[tauri::command]
async fn fotos(s: S<'_>) -> Result<Vec<Foto>, Rechazo> {
    aparte(&s, Sesion::fotos).await
}

#[tauri::command]
async fn comparar(s: S<'_>, id: u32) -> Result<Comparacion, Rechazo> {
    aparte(&s, move |s| s.comparar(id)).await
}

#[tauri::command]
async fn olvidar_fotos(s: S<'_>) -> Result<(), Rechazo> {
    aparte(&s, Sesion::olvidar_fotos).await
}

#[tauri::command]
async fn ignorados(s: S<'_>) -> Result<Vec<Ignorado>, Rechazo> {
    aparte(&s, Sesion::ignorados).await
}

#[tauri::command]
async fn liberar(s: S<'_>, id: u32, cerrar: Vec<u32>) -> Result<Liberacion, Rechazo> {
    aparte(&s, move |s| s.liberar(id, &cerrar)).await
}

#[tauri::command]
async fn ignorar(s: S<'_>, id: u32) -> Result<(), Rechazo> {
    aparte(&s, move |s| s.ignorar(id)).await
}

#[tauri::command]
async fn no_ignorar(s: S<'_>, id: u32) -> Result<(), Rechazo> {
    aparte(&s, move |s| s.no_ignorar(id)).await
}

#[tauri::command]
async fn informe(
    s: S<'_>,
    formato: FormatoInforme,
    ocultar: bool,
    ingles: bool,
) -> Result<String, Rechazo> {
    aparte(&s, move |s| s.informe(formato, ocultar, ingles)).await
}

/// Amplía toda la interfaz, entre el 100 % y el 200 %.
#[tauri::command]
fn ampliar(ventana: tauri::WebviewWindow, factor: f64) -> Result<(), String> {
    let factor = if factor.is_finite() {
        factor.clamp(1.0, 2.0)
    } else {
        1.0
    };
    ventana.set_zoom(factor).map_err(|e| e.to_string())
}

/// Enseña una capa en el explorador de archivos del sistema. No abre su
/// contenido: solo la carpeta que la contiene, con ella marcada.
#[tauri::command]
async fn abrir_ubicacion(s: S<'_>, id: u32) -> Result<(), Rechazo> {
    aparte(&s, move |s| {
        let falta = |detalle| Rechazo {
            motivo: MotivoLimpieza::Desaparecido,
            detalle,
        };
        let ruta = s.ruta_de(id).ok_or_else(|| falta(None))?;
        let m = ruta
            .symlink_metadata()
            .map_err(|e| falta(Some(e.to_string())))?;
        // De un enlace se enseña dónde está, no adónde lleva.
        let ver = match ruta.parent() {
            Some(p) if m.is_symlink() => p,
            _ => &ruta,
        };
        tauri_plugin_opener::reveal_item_in_dir(ver).map_err(|e| Rechazo {
            motivo: MotivoLimpieza::Otro,
            detalle: Some(e.to_string()),
        })
    })
    .await
}

fn main() -> tauri::Result<()> {
    diskspace_platform::pantalla::preparar();
    tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(actualizar::Pendiente::default())
        .manage(Arc::new(Sesion::nueva()))
        .invoke_handler(tauri::generate_handler![
            ubicaciones,
            analizar,
            pausar,
            cancelar,
            disco,
            zonas,
            hijos,
            ficha,
            propuesta,
            registro,
            planificar,
            ejecutar,
            detener,
            restaurar,
            vaciar,
            historial,
            exportar,
            reunir,
            buscar,
            buscar_copias,
            cancelar_copias,
            copias,
            planificar_copias,
            proyectos,
            fotos,
            comparar,
            olvidar_fotos,
            ignorados,
            liberar,
            ignorar,
            no_ignorar,
            informe,
            abrir_ubicacion,
            ampliar,
            actualizar::version,
            actualizar::buscar_actualizacion,
            actualizar::instalar_actualizacion
        ])
        .run(tauri::generate_context!())
}
