# Seguridad

## Qué promete Diskspace

- **Nada protegido se borra.** La lista (sistema, claves, fotos, documentos, repositorios con trabajo sin guardar…) está escrita en Rust, manda sobre cualquier regla y no se puede desactivar.
- **Se toca solo lo revisado.** Si algo cambia entre la revisión y la acción, se omite.
- **Todo se puede deshacer** mientras siga en la papelera. Borrar para siempre es otra acción, con su propia confirmación.
- **La interfaz no puede pedir que se borre una ruta.** Solo envía números de un plan preparado y vuelto a comprobar en Rust.
- **Nada se ejecuta a partir de tu disco.** Los repositorios y configuraciones se leen como datos. Las órdenes de limpieza de otros programas solo se muestran.
- **Una actualización solo se instala si lleva la firma de Diskspace** y la versión firmada coincide con la anunciada.

Lo que aún no está comprobado en cada sistema figura en [PENDIENTE](PENDIENTE.md). El análisis completo, en el [modelo de amenazas](AMENAZAS.md).

## Barreras automáticas

| Barrera | Dónde |
|---|---|
| Solo `diskspace-clean` puede borrar, mover o modificar archivos | `clippy.toml` de cada crate y `scripts/comprobar-destructivas.sh` |
| Solo la app usa la red, y no habla con nadie sin permiso | `scripts/comprobar-red.sh` revisa las dependencias y recorre la app anotando sus conexiones |
| `unsafe` prohibido fuera de `diskspace-platform` | Ajustes de compilación |
| Dependencias bloqueadas, con licencia admitida y sin fallos conocidos | `cargo deny`, `cargo audit` |
| Pruebas de borrado en carpetas desechables y discos en memoria | `diskspace-pruebas`, `scripts/probar-limpieza.sh` |

## Comprobar una descarga

Cada versión incluye `SHA256SUMS`, la lista de componentes (`*.cdx.json`, CycloneDX) y una declaración de procedencia de GitHub:

```sh
sha256sum --check --ignore-missing SHA256SUMS
gh attestation verify <archivo> --repo <dueño>/<repositorio>
```

## Avisar de un fallo

Usa el aviso privado del repositorio (pestaña *Security*, *Report a vulnerability*). No abras una incidencia pública si el fallo puede hacer perder archivos. Indica versión, sistema y pasos; no envíes rutas ni archivos personales.

Se corrige la última versión publicada.
