//! Terminal de Diskspace. Nada cambia en el disco sin `--confirmar`, salvo
//! `restaurar`, que solo devuelve cosas a su sitio.

mod limpieza;
mod producto;
mod significado;

use clap::{Parser, Subcommand, ValueEnum};
use diskspace_core::{Unidades, nombre_visible, ruta_visible};
use diskspace_scan::{
    Analisis, Arbol, Clase, Control, Indice, Opciones, RAIZ, Vista, analizar, marca,
};
use serde_json::{Value, json};
use std::io::{self, IsTerminal, Write};
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

#[derive(Parser)]
#[command(
    name = "diskspace",
    version,
    about = "Muestra qué ocupa el disco y ayuda a liberar espacio. No cambia nada sin --confirmar."
)]
struct Args {
    #[command(subcommand)]
    orden: Orden,
}

#[derive(Subcommand)]
enum Orden {
    /// Muestra qué es cada cosa y si se puede retirar
    Capas {
        /// Carpeta que se analiza; por defecto, la personal
        ruta: Option<PathBuf>,
        /// Escribe el resultado en JSON
        #[arg(long)]
        json: bool,
        /// Capas por zona; el resto se resume
        #[arg(long, default_value_t = 12, value_name = "N")]
        maximo: usize,
    },
    /// Explica un archivo o carpeta: qué es, qué pasa si se borra y qué se ha comprobado
    Explain {
        /// Archivo o carpeta
        ruta: PathBuf,
        /// Escribe el resultado en JSON
        #[arg(long)]
        json: bool,
    },
    /// Prepara un plan para retirar archivos o carpetas. No cambia nada
    Plan {
        /// Archivos o carpetas; con --free, la carpeta donde buscar
        #[arg(required_unless_present = "free")]
        rutas: Vec<PathBuf>,
        /// Busca qué retirar para liberar esta cantidad, por ejemplo 20GB
        #[arg(long, value_name = "TAMAÑO")]
        free: Option<String>,
        /// Escribe el resultado en JSON
        #[arg(long)]
        json: bool,
    },
    /// Busca por nombre y con filtros: tipo:video tamaño:>1GB edad:>6m ruta:fotos
    Buscar {
        /// Palabras y filtros. Un «-» delante excluye; si va lo primero, escribe antes «--»
        #[arg(required = true)]
        texto: Vec<String>,
        /// Dónde buscar; por defecto, la carpeta personal
        #[arg(long, value_name = "RUTA")]
        en: Option<PathBuf>,
        /// Escribe el resultado en JSON
        #[arg(long)]
        json: bool,
        /// Resultados que se muestran
        #[arg(long, default_value_t = 50, value_name = "N", value_parser = clap::value_parser!(u32).range(1..=1000))]
        maximo: u32,
    },
    /// Encuentra archivos con el mismo contenido, byte a byte
    Duplicados {
        /// Dónde buscar; por defecto, la carpeta personal
        ruta: Option<PathBuf>,
        /// Tamaño desde el que se comparan
        #[arg(long, default_value = "1MB", value_name = "TAMAÑO")]
        minimo: String,
        /// Prepara un plan que deja una copia de cada. No cambia nada
        #[arg(long)]
        plan: bool,
        /// Escribe el resultado en JSON
        #[arg(long)]
        json: bool,
    },
    /// Muestra tus proyectos: qué pueden volver a crear y el estado de Git
    Proyectos {
        /// Dónde buscar; por defecto, la carpeta personal
        ruta: Option<PathBuf>,
        /// Escribe el resultado en JSON
        #[arg(long)]
        json: bool,
    },
    /// Compara con el análisis anterior de la misma carpeta, y guarda este
    Crecido {
        /// Carpeta; por defecto, la personal
        ruta: Option<PathBuf>,
        /// Número del análisis anterior; por defecto, el último
        #[arg(long, value_name = "N")]
        desde: Option<u32>,
        /// Escribe el resultado en JSON
        #[arg(long)]
        json: bool,
    },
    /// Deja de sugerir archivos o carpetas
    Ignorar {
        /// Archivos o carpetas
        #[arg(required = true)]
        rutas: Vec<PathBuf>,
    },
    /// Muestra lo que no se sugiere
    Ignorados {
        /// Vuelve a sugerir el que tiene este número
        #[arg(long, value_name = "N")]
        quitar: Option<u32>,
        /// Escribe el resultado en JSON
        #[arg(long)]
        json: bool,
    },
    /// Escribe un informe de lo que ocupa el disco
    Informe {
        /// Carpeta; por defecto, la personal
        ruta: Option<PathBuf>,
        /// Formato
        #[arg(long, value_enum, default_value = "html")]
        formato: producto::Formato,
        /// Sin rutas ni nombres de tus archivos
        #[arg(long)]
        ocultar_rutas: bool,
        /// En inglés
        #[arg(long)]
        ingles: bool,
        /// Guárdalo en Descargas en lugar de mostrarlo
        #[arg(long)]
        guardar: bool,
    },
    /// Ejecuta un plan: lo mueve a la papelera. Sin --confirmar, solo lo muestra
    Apply {
        /// Número del plan
        plan: u32,
        /// Hazlo de verdad
        #[arg(long)]
        confirmar: bool,
        /// Borra para siempre en lugar de usar la papelera
        #[arg(long)]
        definitivo: bool,
        /// Con --definitivo, borra también lo que es contenido tuyo aunque haya varios elementos
        #[arg(long, requires = "definitivo")]
        incluir_personal: bool,
        /// Escribe el resultado en JSON
        #[arg(long)]
        json: bool,
    },
    /// Muestra lo que se ha retirado y si aún se puede restaurar
    Historial {
        /// Escribe el resultado en JSON
        #[arg(long)]
        json: bool,
        /// Guarda una copia en Descargas
        #[arg(long, value_enum, conflicts_with = "json")]
        exportar: Option<limpieza::Copia>,
    },
    /// Devuelve a su sitio lo que una operación movió a la papelera. Nunca sobrescribe
    Restaurar {
        /// Número de la operación
        operacion: u32,
        /// Si el sitio está ocupado, usa un nombre parecido
        #[arg(long)]
        otro_nombre: bool,
        /// Escribe el resultado en JSON
        #[arg(long)]
        json: bool,
    },
    /// Borra para siempre lo que una operación movió a la papelera, y nada más
    Vaciar {
        /// Número de la operación
        operacion: u32,
        /// Hazlo de verdad
        #[arg(long)]
        confirmar: bool,
        /// Escribe el resultado en JSON
        #[arg(long)]
        json: bool,
    },
    /// Analiza una carpeta y muestra lo que más ocupa
    Scan {
        /// Carpeta que se analiza
        #[arg(default_value = ".")]
        ruta: PathBuf,
        /// Escribe el resultado en JSON
        #[arg(long)]
        json: bool,
        /// Niveles que se muestran
        #[arg(long, default_value_t = 2, value_name = "N")]
        niveles: usize,
        /// Elementos por carpeta; el resto se resume
        #[arg(long, default_value_t = 12, value_name = "N")]
        maximo: usize,
        /// Convención de tamaños; por defecto, la del sistema
        #[arg(long, value_enum)]
        unidades: Option<Convencion>,
        /// Hilos de lectura
        #[arg(long, value_name = "N", value_parser = clap::value_parser!(u8).range(1..=64))]
        hilos: Option<u8>,
    },
}

#[derive(Clone, Copy, ValueEnum)]
enum Convencion {
    /// 1 KB = 1000 bytes
    Decimales,
    /// 1 KB = 1024 bytes
    Binarias,
}

fn main() -> ExitCode {
    let orden = match Args::parse().orden {
        Orden::Capas { ruta, json, maximo } => return significado::capas(ruta, json, maximo),
        Orden::Explain { ruta, json } => return significado::explicar(&ruta, json),
        Orden::Plan { rutas, free, json } => {
            return match free {
                None => limpieza::plan(&rutas, json),
                Some(_) if rutas.len() > 1 => {
                    significado::fallo("Con --free, indica una sola carpeta.")
                }
                Some(f) => producto::plan_por_cantidad(&f, rutas.into_iter().next(), json),
            };
        }
        Orden::Buscar {
            texto,
            en,
            json,
            maximo,
        } => return producto::buscar(&texto, en, json, maximo),
        Orden::Duplicados {
            ruta,
            minimo,
            plan,
            json,
        } => return producto::duplicados(ruta, &minimo, plan, json),
        Orden::Proyectos { ruta, json } => return producto::proyectos(ruta, json),
        Orden::Crecido { ruta, desde, json } => return producto::crecido(ruta, desde, json),
        Orden::Ignorar { rutas } => return producto::ignorar(&rutas),
        Orden::Ignorados { quitar, json } => return producto::ignorados(quitar, json),
        Orden::Informe {
            ruta,
            formato,
            ocultar_rutas,
            ingles,
            guardar,
        } => return producto::informe(ruta, formato, ocultar_rutas, ingles, guardar),
        Orden::Apply {
            plan,
            confirmar,
            definitivo,
            incluir_personal,
            json,
        } => return limpieza::aplicar(plan, confirmar, definitivo, incluir_personal, json),
        Orden::Historial { json, exportar } => return limpieza::historial(json, exportar),
        Orden::Restaurar {
            operacion,
            otro_nombre,
            json,
        } => return limpieza::restaurar(operacion, otro_nombre, json),
        Orden::Vaciar {
            operacion,
            confirmar,
            json,
        } => return limpieza::vaciar(operacion, confirmar, json),
        otra @ Orden::Scan { .. } => otra,
    };
    let Orden::Scan {
        ruta,
        json,
        niveles,
        maximo,
        unidades,
        hilos,
    } = orden
    else {
        return ExitCode::from(2);
    };
    let u = match unidades {
        Some(Convencion::Decimales) => Unidades::Decimales,
        Some(Convencion::Binarias) => Unidades::Binarias,
        None => Unidades::del_sistema(),
    };
    let control = Arc::new(Control::default());
    let c = Arc::clone(&control);
    if let Err(e) = ctrlc::set_handler(move || c.cancelar()) {
        eprintln!("Aviso: Ctrl+C no mostrará resultados parciales ({e})");
    }
    let mut opciones = Opciones::default();
    if let Some(h) = hilos {
        opciones.hilos = h.into();
    }
    let vivo = io::stderr().is_terminal();
    let r = analizar(&ruta, &opciones, &control, &mut |p, _| {
        if vivo {
            let zona: String = ruta_visible(&p.zona).chars().take(60).collect();
            eprint!(
                "\r\x1b[K{} elementos · {} · {zona}",
                miles(p.elementos),
                u.escribir(p.en_disco)
            );
        }
    });
    if vivo {
        eprint!("\r\x1b[K");
    }
    let a = match r {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{}: {e}", ruta_visible(&ruta));
            return ExitCode::from(2);
        }
    };
    let salida = if json {
        serde_json::to_string_pretty(&a_json(&a, niveles, maximo)).unwrap_or_default() + "\n"
    } else {
        a_texto(&a, niveles, maximo, u)
    };
    // Con `| head` la tubería se cierra antes: no es un error.
    let _ = io::stdout().lock().write_all(salida.as_bytes());
    if a.cancelado {
        ExitCode::from(130)
    } else {
        ExitCode::SUCCESS
    }
}

fn miles(n: u64) -> String {
    let s = n.to_string();
    let mut r = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            r.push('.');
        }
        r.push(c);
    }
    r
}

/// Los `maximo` mayores y un resumen del resto: elementos y bytes.
fn mayores(a: &Arbol, i: Indice, maximo: usize) -> (Vec<Vista<'_>>, u64, u64) {
    let mut h: Vec<_> = a.hijos(i).collect();
    h.sort_by(|x, y| {
        y.total
            .en_disco
            .cmp(&x.total.en_disco)
            .then_with(|| x.nombre.cmp(&y.nombre))
    });
    let resto = h.split_off(maximo.min(h.len()));
    (
        h,
        resto.len() as u64,
        resto.iter().map(|v| v.total.en_disco).sum(),
    )
}

/// Un paquete se presenta entero.
fn se_abre(v: &Vista<'_>) -> bool {
    v.es(marca::CARPETA) && !v.es(marca::PAQUETE)
}

fn notas(v: &Vista<'_>) -> Vec<&'static str> {
    [
        (marca::ENLACE, "enlace"),
        (marca::NUBE, "en la nube"),
        (marca::REPETIDO, "otro nombre de un archivo ya contado"),
        (marca::OTRO_VOLUMEN, "otro volumen, no se ha leído"),
        (marca::INCOMPLETA, "incompleta"),
    ]
    .into_iter()
    .filter(|(m, _)| v.es(*m))
    .map(|(_, t)| t)
    .collect()
}

fn a_texto(a: &Analisis, niveles: usize, maximo: usize, u: Unidades) -> String {
    use std::fmt::Write;
    fn rama(s: &mut String, a: &Arbol, i: Indice, nivel: usize, tope: (usize, usize), u: Unidades) {
        let (h, resto, bytes) = mayores(a, i, tope.1);
        for v in h {
            let barra = if v.es(marca::CARPETA) {
                std::path::MAIN_SEPARATOR_STR
            } else {
                ""
            };
            let n = notas(&v);
            let n = if n.is_empty() {
                String::new()
            } else {
                format!("  ({})", n.join(", "))
            };
            let _ = writeln!(
                s,
                "{:>10}  {}{}{barra}{n}",
                u.escribir(v.total.en_disco),
                "  ".repeat(nivel),
                nombre_visible(&v.nombre)
            );
            if nivel + 1 < tope.0 && se_abre(&v) {
                rama(s, a, v.indice, nivel + 1, tope, u);
            }
        }
        if resto > 0 {
            let _ = writeln!(
                s,
                "{:>10}  {}y {} más",
                u.escribir(bytes),
                "  ".repeat(nivel),
                miles(resto)
            );
        }
    }
    let t = a.arbol.ver(RAIZ).total;
    let mut s = String::new();
    let _ = writeln!(s, "{}\n", ruta_visible(a.arbol.raiz()));
    if niveles > 0 {
        rama(&mut s, &a.arbol, RAIZ, 0, (niveles, maximo), u);
        s.push('\n');
    }
    let hasta = if a.es_maximo() { "hasta " } else { "" };
    let _ = writeln!(s, "En disco      {}", u.escribir(t.en_disco));
    let _ = writeln!(s, "Tamaño lógico {}", u.escribir(t.logico));
    let _ = writeln!(
        s,
        "Se liberaría  {hasta}{} si se borrara todo",
        u.escribir(t.recuperable)
    );
    let _ = writeln!(
        s,
        "Contenido     {} archivos, {} carpetas",
        miles(t.archivos),
        miles(t.carpetas)
    );
    let _ = writeln!(s, "Tiempo        {:.2} s", a.duracion.as_secs_f64());
    if a.cancelado {
        s.push_str("\nAnálisis cancelado: los datos son parciales.\n");
    }
    if let Some(d) = a.diferencia() {
        let n = u.escribir(u64::try_from(d.unsigned_abs()).unwrap_or(u64::MAX));
        s.push_str(&if d >= 0 {
            format!("\n{n} no accesibles o reservados por el sistema.\n")
        } else {
            format!("\nLa suma supera en {n} lo que indica el sistema: hay archivos que comparten bloques.\n")
        });
    }
    if a.volumen.comparte_bloques() {
        s.push_str("\nEste sistema de archivos puede compartir bloques entre copias: lo recuperable es un máximo.\n");
    } else if a.volumen.admite_instantaneas() {
        s.push_str("\nSi hay instantáneas, el espacio puede no volver hasta que caduquen.\n");
    }
    let sin_permiso = a
        .problemas
        .iter()
        .filter(|p| p.clase == Clase::SinPermiso)
        .count();
    if !a.problemas.is_empty() {
        let _ = writeln!(
            s,
            "\nNo pude leer {} ubicaciones ({} por permisos): los resultados pueden estar incompletos.",
            miles(a.problemas.len() as u64),
            miles(sin_permiso as u64)
        );
        for p in a.problemas.iter().take(5) {
            let _ = writeln!(s, "  {}: {}", ruta_visible(&p.ruta), p.detalle);
        }
    }
    s
}

fn a_json(a: &Analisis, niveles: usize, maximo: usize) -> Value {
    fn nodo(a: &Arbol, v: &Vista<'_>, quedan: usize, maximo: usize) -> Value {
        let mut j = json!({
            "nombre": nombre_visible(&v.nombre),
            "carpeta": v.es(marca::CARPETA),
            "enDisco": v.total.en_disco,
            "logico": v.total.logico,
            "recuperable": v.total.recuperable,
            "archivos": v.total.archivos,
            "modificado": v.modificado,
        });
        // El nombre visible no permite volver al original: se añaden sus bytes.
        if v.nombre
            .to_str()
            .is_none_or(|s| nombre_visible(&v.nombre) != s)
        {
            let hex: String = v
                .nombre
                .as_encoded_bytes()
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect();
            j["nombreHex"] = hex.into();
        }
        let n = notas(v);
        if !n.is_empty() {
            j["notas"] = json!(n);
        }
        if quedan > 0 && se_abre(v) {
            let (h, resto, bytes) = mayores(a, v.indice, maximo);
            j["hijos"] = h.iter().map(|h| nodo(a, h, quedan - 1, maximo)).collect();
            if resto > 0 {
                j["resto"] = json!({ "elementos": resto, "enDisco": bytes });
            }
        }
        j
    }
    let cuenta = |c| a.problemas.iter().filter(|p| p.clase == c).count();
    let mut raiz = nodo(&a.arbol, &a.arbol.ver(RAIZ), niveles, maximo);
    raiz["nombre"] = ruta_visible(a.arbol.raiz()).into();
    json!({
        "version": 1,
        "raiz": raiz,
        "sistemaDeArchivos": a.volumen.sistema,
        "recuperableEsMaximo": a.es_maximo(),
        "cancelado": a.cancelado,
        "noAccesibleOReservado": a.diferencia().map(|d| i64::try_from(d).unwrap_or(i64::MAX)),
        "volumen": a.espacio.map(|e| json!({ "total": e.total, "usado": e.usado, "disponible": e.disponible })),
        "problemas": {
            "total": a.problemas.len(),
            "sinPermiso": cuenta(Clase::SinPermiso),
            "desaparecidos": cuenta(Clase::Desaparecido),
            "otros": cuenta(Clase::Otro),
        },
        "medidas": {
            "segundos": a.duracion.as_secs_f64(),
            "primerResultado": a.primer_resultado.as_secs_f64(),
            "memoriaArbol": a.arbol.memoria(),
        },
    })
}
