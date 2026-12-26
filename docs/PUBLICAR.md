# Publicar una versión

El flujo `.github/workflows/publicar.yml` crea todos los paquetes al subir una etiqueta, los instala y abre en Linux y Windows y, si todo va bien, **publica la versión**. Si algo falla, no sale nada. Para aprobar cada versión a mano, exige tu visto bueno en el entorno `publicar`.

> **Sin verificar:** el flujo no se ha ejecutado nunca, porque aún no hay repositorio remoto ni certificados. Los paquetes de Linux y los instaladores de Windows sí se han creado con los mismos scripts en local.

## Una sola vez

### 1. Clave de las actualizaciones

```sh
cd apps/desktop && npx tauri signer generate -w ~/.tauri/diskspace.key
```

Ponle contraseña y guarda la clave y la contraseña en dos sitios seguros fuera del repositorio. **Si la pierdes, las copias ya instaladas no podrán actualizarse más.** Si se filtra, cualquiera podría firmar una versión falsa.

### 2. Windows: Authenticode

Con un certificado `.pfx`, guarda como secretos `WINDOWS_CERTIFICATE` (el archivo en base64) y `WINDOWS_CERTIFICATE_PASSWORD`, y como variable `DISKSPACE_WIN_SELLO`, la dirección de sellado de tiempo de tu proveedor.

Si la clave está en un servicio o dispositivo de firma, usa en su lugar la variable `DISKSPACE_WIN_ORDEN` con su orden completa y `%1` donde va el archivo.

### 3. macOS: Developer ID y notarización

Con una cuenta de Apple Developer (es de pago), crea un certificado *Developer ID Application* y una clave de App Store Connect con acceso *Developer*. El *hardened runtime* ya está activado.

### 4. GitHub

Crea el entorno `publicar`, exige en él tu aprobación y guarda ahí los secretos.

| Secreto | Contenido |
|---|---|
| `TAURI_SIGNING_PRIVATE_KEY`, `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` | Clave del paso 1 |
| `WINDOWS_CERTIFICATE`, `WINDOWS_CERTIFICATE_PASSWORD` | Paso 2 |
| `APPLE_CERTIFICATE`, `APPLE_CERTIFICATE_PASSWORD` | `.p12` en base64 y su contraseña |
| `APPLE_API_KEY`, `APPLE_API_ISSUER`, `APPLE_API_KEY_P8` | Identificador, emisor y contenido de la clave de notarización |

| Variable del repositorio | Contenido |
|---|---|
| `DISKSPACE_ACTUALIZACIONES` | `https://github.com/<dueño>/<repositorio>/releases/latest/download/latest.json` |
| `DISKSPACE_CLAVE_PUBLICA` | Contenido de `diskspace.key.pub` |
| `DISKSPACE_WIN_SELLO` o `DISKSPACE_WIN_ORDEN` | Paso 2 |
| `DISKSPACE_MACOS` | `si` para crear también los paquetes de macOS, sin probar en un Mac |

Protege también las etiquetas `v*`. Con esa dirección, la app solo ve versiones publicadas: los borradores y las versiones preliminares no cuentan. El repositorio tiene que ser público.

**Si falta algo:** sin las tres piezas de la actualización (dirección, clave pública y clave privada), la app sale sin actualizaciones; con solo algunas, el flujo se detiene. Sin certificados, los paquetes salen sin firmar y el flujo avisa.

## Cada versión

1. Pon el número nuevo en `Cargo.toml`, `apps/desktop/package.json` y `apps/desktop/src-tauri/tauri.conf.json`. Ejecuta `cargo check --workspace` y `npm install --package-lock-only` para que los bloqueos lo recojan.
2. Escribe su sección en `CHANGELOG.md`. Es lo que se lee en el aviso de actualización: frases cortas sobre lo que cambia para quien la usa.
3. Regenera las licencias (`python3 -I scripts/licencias.py`) y comprueba las fuentes de las reglas (`python3 -I scripts/verificar-fuentes.py`).
4. Comprueba que el CI está en verde y repasa [PENDIENTE](PENDIENTE.md).
5. Prueba el ciclo completo en sistemas limpios, como se explica abajo.
6. Escribe las notas largas en `docs/versiones/0.2.0.md`; sin ese archivo se usa la sección del CHANGELOG. Etiqueta: `git tag -s v0.2.0 -m "Diskspace 0.2.0" && git push origin v0.2.0`.
7. Espera al flujo. Al terminar, la versión es pública y la web ofrece sus descargas.
8. Descarga los paquetes publicados, compara sus sumas e instálalos en una máquina limpia.
9. Abre una copia de la versión anterior y actualízala de verdad.

## Probar instalar, actualizar y desinstalar

Usa siempre una clave de prueba, nunca la real.

```sh
cd apps/desktop && npx tauri signer generate -w /ruta/segura/prueba.key; cd ../..
export DISKSPACE_ACTUALIZACIONES=https://actualizaciones.prueba/latest.json
export DISKSPACE_CLAVE_PUBLICA="$(cat /ruta/segura/prueba.key.pub)"
export TAURI_SIGNING_PRIVATE_KEY="$(cat /ruta/segura/prueba.key)" TAURI_SIGNING_PRIVATE_KEY_PASSWORD=…

./scripts/empaquetar.sh linux /tmp/v1
# En otra copia del código, con la versión 0.1.1 en tauri.conf.json y CHANGELOG.md:
./scripts/empaquetar.sh linux /tmp/v2 && node scripts/publicar.mjs novedad /tmp/v2 https://actualizaciones.prueba

./scripts/probar-paquetes.sh ubuntu:22.04 deb /tmp/v1 /tmp/v2
./scripts/probar-paquetes.sh ubuntu:22.04 appimage /tmp/v1 /tmp/v2
./scripts/probar-paquetes.sh fedora:43 rpm /tmp/v1 /tmp/v2
```

La prueba instala, abre, comprueba que con las actualizaciones apagadas no hay ninguna petición, simula estar sin red, ofrece un paquete manipulado, actualiza, reinicia y desinstala. Los datos tienen que seguir ahí al final.

En Windows y macOS hay que hacerlo a mano, en una máquina virtual con instantánea. En Windows, mira además que «Eliminar los datos de la aplicación» venga sin marcar al desinstalar.

`./scripts/empaquetar.sh windows` crea los instaladores desde Linux, sin Authenticode. Para distribuir, usa los del flujo.

## Si una versión sale mal

- **Retírala enseguida:** marca la versión como *pre-release* o bórrala. `latest.json` vuelve a ser el de la anterior y deja de ofrecerse.
- **Quien ya la tenga** no vuelve atrás solo: publica cuanto antes una versión con un número mayor.
- **Cambiar de clave:** publica una versión firmada con la clave antigua que lleve dentro la nueva clave pública. Firma con la nueva a partir de la siguiente. Quien se salte la intermedia tendrá que descargar a mano.

## Flatpak

**No se publica en esta versión.** Según la [documentación de permisos](https://docs.flatpak.org/en/latest/sandbox-permissions.html), ni el acceso más amplio (`--filesystem=host`) deja ver todo:

- Quedan fuera `/usr`, `/etc`, `/proc`, `/var`, `/tmp`, `/root` y los datos de otras apps Flatpak (`~/.var/app`). Algunas se pueden pedir aparte; `/usr` y `/etc` aparecen en otra ruta.
- La app no ve los procesos de fuera. No podría saber si algo está abierto y, como lo que no se puede comprobar nunca es «Listo», apenas propondría nada.
- Con permiso para escribir en todo el disco, el aislamiento tampoco protegería a la persona.

Saldría una app que enseña menos y parece más segura de lo que es. Se podría reconsiderar para analizar solo la carpeta personal.
