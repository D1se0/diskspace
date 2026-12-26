# Diskspace

Muestra qué ocupa el disco, explica qué es cada cosa y ayuda a liberar espacio sin romper nada.

**[Descargar la última versión](https://github.com/D1se0/diskspace/releases/latest) · [Web y manual](https://d1se0.github.io/diskspace/)**

Versión 0.1.0. Probada en Linux y en Windows 11. **El soporte de macOS es teórico: no se ha probado en un Mac. No la uses allí todavía.** Todo se procesa en tu equipo; lo único que usa la red es buscar versiones nuevas, y se puede desactivar.

![Mapa del disco](docs/capturas/f7_aviso.png)

## Instalar

| Sistema | Paquete | Quitar |
|---|---|---|
| Debian, Ubuntu | `sudo apt install ./Diskspace_0.1.0_amd64.deb` | `sudo apt remove diskspace` |
| Fedora | `sudo dnf install ./Diskspace-0.1.0-1.x86_64.rpm` | `sudo dnf remove diskspace` |
| Otros Linux | `chmod +x Diskspace_0.1.0_amd64.AppImage` y ábrelo | Borra el archivo |
| Windows 11 | `Diskspace_0.1.0_x64-setup.exe` o `_arm64-setup.exe` | Configuración, Aplicaciones |

Desinstalar **no borra** el historial ni los ajustes: con ellos se devuelve lo que siga en la papelera. Si ya no los quieres, borra `~/.local/share/app.diskspace.desktop`; en Windows, marca la casilla del desinstalador.

Los paquetes no llevan todavía un certificado reconocido, así que Windows avisará al abrir el instalador. Para comprobar una descarga, compara su suma con `SHA256SUMS`. Para crear los paquetes: `./scripts/empaquetar.sh linux` (o `windows`).

## Terminal

```sh
cargo run --release -p diskspace-cli -- scan ~ --niveles 2
cargo run --release -p diskspace-cli -- scan / --json
cargo run --release -p diskspace-cli -- capas ~            # qué es cada cosa y si se puede retirar
cargo run --release -p diskspace-cli -- explain ~/.cache/pip
cargo run --release -p diskspace-cli -- plan ~/.cache/pip      # no toca nada
cargo run --release -p diskspace-cli -- apply 1 --confirmar   # a la papelera; sin --confirmar, simula
cargo run --release -p diskspace-cli -- restaurar 1
cargo run --release -p diskspace-cli -- plan --free 20GB ~    # la combinación de menos riesgo y coste
cargo run --release -p diskspace-cli -- buscar 'tipo:video tamaño:>1GB edad:>6m'
cargo run --release -p diskspace-cli -- duplicados ~          # también: proyectos, crecido, ignorar, ignorados, informe
```

## Desarrollo

```sh
cd apps/desktop && npm ci && npm run dev     # interfaz en http://localhost:5173
npm run check && npm test                    # tipos y lógica
npm run build && npm run test:recorridos     # recorridos, accesibilidad y fluidez
cargo test && ./scripts/comprobar-destructivas.sh
./scripts/probar-desconexion.sh target/debug/diskspace   # discos en memoria, en un contenedor
./scripts/recorridos-reales.sh target/diskspace-desktop  # la app compilada, en un contenedor sin red
./scripts/rendimiento.sh <versión anterior>            # avisa si algo es más de un 10 % más lento
```

Para la app de escritorio sin instalar dependencias del sistema: `docker build -t diskspace-build docker` y `./scripts/contenedor.sh bash -c 'cd apps/desktop && npx tauri build'`.

## Documentos

- Uso y confianza: [privacidad](docs/PRIVACIDAD.md) · [seguridad](docs/SEGURIDAD.md) · [cambios](CHANGELOG.md) · [**qué falta por verificar**](docs/PENDIENTE.md)
- Web: [cómo se trabaja en ella](web/README.md)
- Desarrollo: [arquitectura](docs/ARQUITECTURA.md) · [contribuir y añadir una regla](docs/CONTRIBUIR.md) · [publicar](docs/PUBLICAR.md)
- Registro: [plan](docs/PLAN.md) · [decisiones](docs/DECISIONES.md) · [amenazas](docs/AMENAZAS.md) · [revisión visual](docs/QA-VISUAL.md) · [medidas](docs/MEDIDAS.md)

Licencia MIT o Apache 2.0, a elegir. [Licencias de terceros](LICENCIAS-TERCEROS.txt).
