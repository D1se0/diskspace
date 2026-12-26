# Contribuir

Prioridades, en este orden: no perder datos, decir la verdad, claridad, velocidad y aspecto.

## Preparar el equipo

Hacen falta Rust (la versión de `rust-toolchain.toml` se instala sola), Node 24 y Docker. Las dependencias de escritorio están en una imagen; no hay que instalarlas.

```sh
cd apps/desktop && npm ci && npm run dev      # interfaz con datos de ejemplo
docker build -t diskspace-build docker          # una vez
./scripts/contenedor.sh bash -c 'cd apps/desktop && npx tauri build --no-bundle'
```

## Antes de proponer un cambio

```sh
cargo fmt --all --check && cargo test --workspace --exclude diskspace-desktop
./scripts/contenedor.sh cargo clippy --workspace --all-targets -- -D warnings
./scripts/comprobar-destructivas.sh && ./scripts/comprobar-red.sh
cd apps/desktop && npm run check && npm test && npm run build && npm run test:recorridos
./scripts/probar-windows.sh     # motor en el cliente Windows de `.env`, en un disco virtual
./scripts/recorridos-windows.sh 'C:\ruta\diskspace-desktop.exe'  # ventana, con la sesión abierta
./scripts/probar-macos.sh       # motor en Darling; no sustituye a un Mac
```

**Nunca pruebes un borrado sobre archivos reales.** Usa `diskspace-pruebas` o `scripts/probar-limpieza.sh`, que trabaja en discos en memoria dentro de un contenedor.

- Todo lo que borre, mueva o modifique archivos va en `diskspace-clean`.
- Si cambias la interfaz, haz capturas (`npm run capturas -- <carpeta>`) y míralas: 900×600, texto al 200 %, claro, oscuro, alto contraste e idiomas.
- Si no lo has probado en un sistema, escribe «sin verificar en X» en [PENDIENTE](PENDIENTE.md).
- Las dependencias nuevas obligan a regenerar las licencias: `python3 -I scripts/licencias.py`.

## Añadir una regla

Una regla dice qué es una carpeta y si se puede retirar. Vive en `rules/desarrollo.toml` o `rules/sistema.toml` y se compila dentro del programa.

```toml
[[rule]]
id = "gradle.build"
version = 1
text = "compilacion"
app = "Gradle"
cmd = "gradle build"
category = "artefactos-compilacion"
base_verdict = "regenerable"
source = "https://docs.gradle.org/current/userguide/directory_layout.html"
quote = "build"
match = { dir_name = "build", requires_any_sibling = ["build.gradle", "build.gradle.kts"] }
blockers = { open_handles = true, active_days = 7 }
tests = { match = ["all:~/app/build + build.gradle.kts", "all:~/app/build + build.gradle"], no_match = ["all:~/app/build + package.json"], blocked = ["open", "active"] }
```

1. **Busca la documentación oficial.** `source` es su dirección y `quote`, un texto que aparece allí tal cual. Si no lo encuentras, pon `verified = false`: la regla explicará la carpeta, pero no la propondrá.
2. **Di cómo reconocerla** en `match`. Un nombre corriente como `build` no basta: exige un vecino o un contenido propio.

   | Campo | Significado |
   |---|---|
   | `paths` | Rutas exactas por sistema (`all`, `linux`, `macos`, `windows`). `*` vale por un nombre |
   | `dir_name` | Carpeta con ese nombre en cualquier sitio |
   | `requires_sibling`, `requires_any_sibling` | Archivos que debe tener al lado: todos o uno |
   | `requires_inside`, `any_dir` | Contenido obligatorio; con `any_dir`, sin importar el nombre |
   | `extensions`, `under` | Archivos con esas extensiones dentro de una carpeta |

3. **Elige el veredicto más prudente que sea cierto.** `listo` es para lo que se repone solo y sin coste. `regenerable`, si cuesta tiempo o descarga. `decide-tu`, si alguien puede guardar ahí algo suyo. Ante la duda, `decide-tu`.
4. **Añade los frenos** en `blockers`: `open_handles`, `modified_within_minutes`, `active_days` y `lockfiles`. Solo empeoran el veredicto.
5. **Pon los textos.** Reutiliza uno de `rules/textos.toml` o crea otro en español e inglés, con las cinco respuestas.
6. **Si existe una orden oficial** que lo limpie mejor, indícala con `action = { kind = "official-tool", command = ["brew", "cleanup"] }`. Diskspace la enseña; no la ejecuta.
7. **Escribe sus casos** en `tests`: rutas que reconoce, rutas parecidas que no y qué la frena. El formato es `sistema:ruta + vecino > contenido`.

Comprueba:

```sh
cargo test -p diskspace-classify
python3 -I scripts/verificar-fuentes.py      # descarga cada fuente y busca la cita
```

Al cambiar una regla publicada, sube su `version`. Una regla no puede desproteger nada: la lista protegida se mira antes.
