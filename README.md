<div align="center">

<a href="https://d1se0.github.io/diskspace/">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/readme/cabecera-oscuro.webp">
    <img src="docs/readme/cabecera-claro.webp" alt="Diskspace: mira qué ocupa tu disco y qué puedes retirar" width="100%">
  </picture>
</a>

[![CI](https://github.com/D1se0/diskspace/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/D1se0/diskspace/actions/workflows/ci.yml)
[![Web](https://github.com/D1se0/diskspace/actions/workflows/web.yml/badge.svg?branch=main)](https://d1se0.github.io/diskspace/)
[![Versión](https://img.shields.io/github/v/release/D1se0/diskspace?label=versi%C3%B3n&color=1e8263)](https://github.com/D1se0/diskspace/releases/latest)
[![Licencia](https://img.shields.io/badge/licencia-MIT%20o%20Apache%202.0-7a5aa6)](#licencia)

**[Descargar](#instalar)** &nbsp;·&nbsp; **[Web y manual](https://d1se0.github.io/diskspace/)** &nbsp;·&nbsp; **[Las 84 reglas](https://d1se0.github.io/diskspace/reglas/)** &nbsp;·&nbsp; **[Hoja de ruta](https://d1se0.github.io/diskspace/hoja-de-ruta/)**

</div>

Los analizadores de disco te dicen que una carpeta ocupa 24 GB. **Diskspace te dice qué es, quién la creó, qué pasa si la borras y cómo recuperarla.** Después te ayuda a retirarla con marcha atrás.

- **Explica antes de proponer.** 84 reglas, cada una con su fuente oficial, y nueve comprobaciones antes de decir que algo se puede retirar.
- **Lo desconocido nunca es seguro.** Si no reconoce una carpeta, lo dice y no la propone.
- **Se puede deshacer.** Lo que mueves a la papelera se devuelve desde el historial mientras siga en ella.
- **Todo pasa en tu equipo.** Sin cuentas ni telemetría.

<p align="center"><img src="docs/readme/demo.gif" alt="Recorrido por la app: se abre la ficha de una capa, se piden 50 GB y se buscan duplicados" width="860"></p>

<p align="center"><sub>La interfaz real, con datos de ejemplo. <a href="https://d1se0.github.io/diskspace/">Pruébala en la web</a> sin instalar nada.</sub></p>

## Contenido

[Instalar](#instalar) · [Qué hace](#qué-hace) · [Los cinco veredictos](#los-cinco-veredictos) · [Terminal](#terminal) · [Seguridad y privacidad](#seguridad-y-privacidad) · [Rendimiento](#rendimiento) · [Estado](#estado-del-proyecto) · [Cómo está hecho](#cómo-está-hecho) · [Desarrollo](#desarrollo) · [Documentos](#documentos)

## Instalar

| Sistema | Descarga | Después |
|---|---|---|
| **Windows 11** | [Instalador x64](https://github.com/D1se0/diskspace/releases/latest/download/Diskspace_0.1.1_x64-setup.exe) · [ARM64](https://github.com/D1se0/diskspace/releases/latest/download/Diskspace_0.1.1_arm64-setup.exe) | Ábrelo. No pide permisos de administrador |
| **Debian, Ubuntu** | [`.deb`](https://github.com/D1se0/diskspace/releases/latest/download/Diskspace_0.1.1_amd64.deb) | `sudo apt install ./Diskspace_0.1.1_amd64.deb` |
| **Fedora** | [`.rpm`](https://github.com/D1se0/diskspace/releases/latest/download/Diskspace-0.1.1-1.x86_64.rpm) | `sudo dnf install ./Diskspace-0.1.1-1.x86_64.rpm` |
| **Otros Linux** | [AppImage](https://github.com/D1se0/diskspace/releases/latest/download/Diskspace_0.1.1_amd64.AppImage) | `chmod +x Diskspace_0.1.1_amd64.AppImage` y ábrelo |
| **Solo la terminal** | [Linux](https://github.com/D1se0/diskspace/releases/latest/download/diskspace-terminal-linux-x86_64.tar.gz) · [Windows](https://github.com/D1se0/diskspace/releases/latest/download/diskspace-terminal-windows-x86_64.exe) | Un único programa, sin instalación |

> [!NOTE]
> Los paquetes no llevan todavía un certificado reconocido, así que **Windows avisará** al abrir el instalador. Para confirmar que tu descarga es la original, compárala con [`SHA256SUMS`](https://github.com/D1se0/diskspace/releases/latest/download/SHA256SUMS) o ejecuta `gh attestation verify <archivo> --repo D1se0/diskspace`.

<details>
<summary><b>Desinstalar</b></summary>

| Sistema | Cómo |
|---|---|
| Windows 11 | Configuración › Aplicaciones › Diskspace › Desinstalar |
| Debian, Ubuntu | `sudo apt remove diskspace` |
| Fedora | `sudo dnf remove diskspace` |
| AppImage | Borra el archivo |

El historial y los ajustes **se conservan**, porque con ellos se devuelve lo que siga en la papelera. Si ya no los quieres, borra `~/.local/share/app.diskspace.desktop`; en Windows, marca la casilla del desinstalador.

</details>

## Qué hace

### Dibuja tu disco como un terreno

Cada columna es una zona del disco y cada capa, algo que reconoces: lo reciente arriba, lo antiguo abajo. El grosor es el tamaño y la textura dice si se puede retirar. Si prefieres una tabla, la lista tiene lo mismo.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/readme/mapa-oscuro.webp">
  <img src="docs/readme/mapa-claro.webp" alt="Mapa del disco: siete columnas de capas con su nombre y su tamaño" width="100%">
</picture>

### Responde las preguntas que importan

Pulsa una capa y verás qué es, qué pasa si la borras, cómo se recupera, cuánto ganas y quién la usa, con lo que se ha comprobado y lo que no.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/readme/ficha-oscuro.webp">
  <img src="docs/readme/ficha-claro.webp" alt="Ficha de una capa con sus respuestas y comprobaciones" width="100%">
</picture>

### Reúne justo lo que necesitas

<table>
<tr>
<td width="50%" valign="top">
<picture><source media="(prefers-color-scheme: dark)" srcset="docs/readme/reunir-oscuro.webp"><img src="docs/readme/reunir-claro.webp" alt="Reunir 20 GB con ocho elementos"></picture>
<br><b>«Necesito 20 GB»</b><br>Propone la combinación de menos riesgo y menos coste. Lo personal no entra.
</td>
<td width="50%" valign="top">
<picture><source media="(prefers-color-scheme: dark)" srcset="docs/readme/duplicados-oscuro.webp"><img src="docs/readme/duplicados-claro.webp" alt="Archivos duplicados con las copias que sobran marcadas"></picture>
<br><b>Duplicados exactos</b><br>Compara el contenido completo y siempre conserva una copia.
</td>
</tr>
</table>

### Y además

| | |
|---|---|
| **Buscar** | Filtros que se combinan: `tipo:video tamaño:>1GB edad:>6m` |
| **Proyectos** | Dependencias y compilaciones de cada proyecto, y si tiene cambios sin subir |
| **Qué ha crecido** | Compara dos análisis y enseña la diferencia |
| **Historial** | Todo lo que has retirado y cómo devolverlo |
| **Ignorados** | Lo que no quieres que vuelva a sugerir |
| **Informe** | Un resumen para guardar o compartir |
| **A tu gusto** | Español e inglés, tema claro, oscuro y de alto contraste, texto hasta el 200 % y uso completo con teclado |

## Los cinco veredictos

| Veredicto | Qué significa | Ejemplo |
|---|---|---|
| **Listo para retirar** | Reconocido, comprobado y se repone solo | Caché de npm |
| **Regenerable con coste** | Se recupera, pero cuesta tiempo o descarga | Dependencias de un proyecto |
| **Decide tú** | Es tuyo o no se puede saber si lo quieres | Un vídeo de hace dos años |
| **En uso o con dependencias** | Algo lo tiene abierto o lo necesita | Una aplicación instalada |
| **Protegido** | Nunca se toca | El sistema, tus claves SSH |

Las comprobaciones solo pueden empeorar un veredicto, nunca mejorarlo. Lo que no se ha podido comprobar cuenta en contra.

## Terminal

`diskspace` hace lo mismo que la app y puede dar sus resultados en JSON.

```sh
diskspace capas ~                      # qué es cada cosa y si se puede retirar
diskspace explain ~/.cache/pip         # la ficha de una carpeta
diskspace plan --free 20GB ~           # reunir 20 GB con el menor riesgo; no toca nada
diskspace apply 1                      # simula el plan 1
diskspace apply 1 --confirmar          # lo mueve a la papelera
diskspace restaurar 1                  # lo devuelve
diskspace buscar 'tipo:video tamaño:>1GB edad:>6m'
```

También: `scan`, `vaciar`, `historial`, `duplicados`, `proyectos`, `crecido`, `ignorar`, `ignorados` e `informe`. [Todas las órdenes y opciones, en el manual](https://d1se0.github.io/diskspace/manual/).

## Seguridad y privacidad

- **Revisas antes de mover.** Nada se retira sin que veas la lista completa.
- **Se vuelve a comprobar justo antes.** Si algo ha cambiado desde que lo revisaste, se omite.
- **Lo tuyo lo decides tú.** Fotos, vídeos y documentos nunca se proponen solos, pero puedes retirarlos. Para borrarlos para siempre hay que leer los riesgos y desbloquearlo en cada operación.
- **Un bloqueo tiene salida.** Si algo está en uso, la ficha dice por qué y te deja quitar el bloqueo. Lo protegido no se desbloquea nunca.
- **La papelera no se confunde con espacio libre.** Mover no libera hasta vaciar, y la app lo dice así.
- **Aguanta cortes.** Si se va la luz a media operación, al volver sabe qué se movió y qué no.
- **Una sola pieza toca tus archivos.** El resto del código no puede hacerlo, y una comprobación automática lo vigila.
- **Una única conexión posible:** buscar versiones nuevas, y se puede desactivar. La 0.1.1 no la lleva activada.

Más en [privacidad](docs/PRIVACIDAD.md), [seguridad](docs/SEGURIDAD.md) y [amenazas](docs/AMENAZAS.md).

## Rendimiento

| Medida, con un millón de archivos | Resultado |
|---|---|
| Primeros resultados | 1–4 ms |
| Análisis completo, sin nada en memoria | 3,4–4,2 s |
| Análisis completo, repetido | 1,3 s |
| Memoria del motor | 50 MB |

En una máquina virtual Linux con 8 procesadores y ext4. Son cifras de ese equipo, no una promesa: [cómo se midió](docs/MEDIDAS.md).

## Estado del proyecto

| | Estado |
|---|---|
| **Linux x86-64** | Probado, también instalar y desinstalar en sistemas limpios |
| **Windows 11 x64** | Probado en una máquina virtual |
| **Windows 11 ARM64** | Se crea el instalador, sin ejecutar en un equipo ARM |
| **macOS** | Teórico. Compila, pero nadie ha usado la app en un Mac: sin descargas y **no la uses allí todavía** |

Es una primera versión. Ten copia de lo que te importe, como con cualquier herramienta que borra archivos. La lista completa de límites está en [qué falta por verificar](docs/PENDIENTE.md).

## Cómo está hecho

Rust hace todo el trabajo; la interfaz, en Svelte y Canvas 2D sobre Tauri, pinta y pide, pero no decide qué se puede borrar.

```mermaid
flowchart LR
  A["Leer<br>el disco"] --> B["Reconocer<br>84 reglas"] --> C["Comprobar<br>9 evidencias"] --> D["Explicar<br>el veredicto"] --> E["Mover<br>a la papelera"] --> F["Historial<br>y deshacer"]
```

| Carpeta | Contenido |
|---|---|
| [`crates/`](crates) | El motor: leer, reconocer, comprobar, retirar y la terminal |
| [`apps/desktop/`](apps/desktop) | La app de escritorio |
| [`rules/`](rules) | Las reglas, en TOML y con su fuente |
| [`web/`](web) | La [web y el manual](https://d1se0.github.io/diskspace/) |
| [`scripts/`](scripts) | Pruebas en contenedores, paquetes y publicación |

La [arquitectura](docs/ARQUITECTURA.md) lo explica pieza a pieza.

## Desarrollo

Necesitas Rust, Node 24 y Docker. En Debian y Ubuntu, además, las bibliotecas de WebKitGTK que instala [el CI](.github/workflows/ci.yml).

```sh
git clone https://github.com/D1se0/diskspace && cd diskspace
cargo run --release -p diskspace-cli -- capas ~      # la terminal
cd apps/desktop && npm ci && npm run dev             # la interfaz, en http://localhost:5173
```

<details>
<summary><b>Pruebas y paquetes</b></summary>

```sh
cargo test --workspace                               # motor, terminal y app
cd apps/desktop && npm run check && npm test         # tipos y lógica de la interfaz
npm run build && npm run test:recorridos             # recorridos, accesibilidad y fluidez

./scripts/ensayar-ci.sh ci calidad                   # los pasos de GitHub Actions, en tu equipo
./scripts/empaquetar.sh linux                        # paquetes; también: windows
```

Las pruebas que borran trabajan siempre en carpetas temporales o discos en memoria.

</details>

La forma más útil de ayudar es [añadir una regla](docs/CONTRIBUIR.md): un bloque de TOML con su fuente y sus casos de prueba. Para contar un fallo, abre una [incidencia](https://github.com/D1se0/diskspace/issues).

## Documentos

- **Uso y confianza:** [manual](https://d1se0.github.io/diskspace/manual/) · [privacidad](docs/PRIVACIDAD.md) · [seguridad](docs/SEGURIDAD.md) · [cambios](CHANGELOG.md) · [qué falta por verificar](docs/PENDIENTE.md)
- **Desarrollo:** [arquitectura](docs/ARQUITECTURA.md) · [contribuir](docs/CONTRIBUIR.md) · [publicar](docs/PUBLICAR.md) · [la web](web/README.md)
- **Registro:** [plan](docs/PLAN.md) · [decisiones](docs/DECISIONES.md) · [amenazas](docs/AMENAZAS.md) · [revisión visual](docs/QA-VISUAL.md) · [medidas](docs/MEDIDAS.md)

## Licencia

[MIT](LICENSE-MIT) o [Apache 2.0](LICENSE-APACHE), a elegir. El software de terceros está en [LICENCIAS-TERCEROS.txt](LICENCIAS-TERCEROS.txt).
