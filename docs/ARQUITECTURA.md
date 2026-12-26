# Arquitectura

Rust hace todo el trabajo. La interfaz (Svelte y Canvas 2D dentro de Tauri) pinta y pide; no decide qué se puede borrar ni conoce rutas para hacerlo.

```
apps/desktop/src          interfaz: mapa, lista, fichas, revisión
        │  36 órdenes con tipos generados desde Rust (ts-rs)
apps/desktop/src-tauri    ventana, permisos y actualizaciones
        │                                  crates/diskspace-cli  terminal
        └──────────── diskspace-sesion ───────────────┘
   un análisis de principio a fin, igual para la app y la terminal
        │
   scan → classify → evidence → clean → store
```

| Crate | Qué hace |
|---|---|
| `diskspace-core` | Tipos de dominio y motor de veredictos. Sin archivos, red ni reloj |
| `diskspace-platform` | Todo lo que cambia entre Windows, macOS y Linux. Único sitio con `unsafe` |
| `diskspace-scan` | Recorre el disco y cuenta el tamaño real, con enlaces duros y archivos dispersos |
| `diskspace-classify` | Reconoce qué es cada cosa con las reglas de `rules/` y aplica la lista protegida |
| `diskspace-evidence` | Qué lo usa, quién lo creó, estado de Git, paquetes instalados |
| `diskspace-dupes` | Duplicados exactos |
| `diskspace-clean` | Plan, papelera, restauración y borrado. **Única crate que toca archivos de la persona** |
| `diskspace-store` | Historial en SQLite, con sus migraciones |
| `diskspace-sesion` | Une todo lo anterior y guarda el estado de un análisis |
| `diskspace-cli` | Las mismas funciones en la terminal |
| `diskspace-pruebas` | Carpetas desechables. Solo se usa en pruebas |

## Del disco al veredicto

1. **Leer.** Hasta 16 hilos recorren la raíz sin seguir enlaces. Lo pequeño se agrupa para que la memoria no crezca con el disco.
2. **Reconocer.** Primero se mira si está protegido; después, qué regla encaja. Sin regla, el resultado nunca es «Listo».
3. **Comprobar.** Los bloqueos de la regla y las evidencias del sistema solo pueden empeorar el veredicto. Lo que no se puede comprobar cuenta en contra.
4. **Explicar.** La ficha responde qué es, qué pasa al borrarlo, cómo se recupera, cuánto se gana y de quién es.

El veredicto sale siempre igual con los mismos datos y cada paso queda a la vista en la ficha.

## De la bandeja al disco

1. La interfaz manda números de capas. `diskspace-clean` prepara un plan con la identidad y la huella de todo el contenido y lo guarda.
2. La persona revisa y confirma. La interfaz manda el número del plan, no rutas.
3. Por cada elemento se repiten todas las comprobaciones. Si algo ha cambiado, se omite y se dice.
4. El paso se anota en SQLite **antes** de darlo. Tras un cierre inesperado, al abrir se concilia lo anotado con lo que hay.

## Decisiones que conviene conocer antes de cambiar algo

- El contrato TypeScript se genera con `cargo test -p diskspace-core`. No se edita a mano.
- Añadir una orden exige declararla en `build.rs` y dar su permiso en `capabilities/`.
- Las migraciones de SQLite se añaden al final de la lista. Nunca se cambia una ya publicada; `migra_desde_cada_version_anterior` lo comprueba.
- El progreso se envía a lo sumo diez veces por segundo.
- Una actualización se instala con el mismo cerrojo que usa la limpieza: no pueden coincidir.

El porqué de cada elección está en [DECISIONES](DECISIONES.md).
