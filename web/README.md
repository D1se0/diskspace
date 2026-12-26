# La web de Diskspace

Explica [Diskspace](https://github.com/D1se0/diskspace), un analizador de disco para Linux y Windows: cómo funciona, todas sus opciones, sus reglas y lo que viene después.

**https://d1se0.github.io/diskspace/**

La página es una perforación. El testigo que baja por ella está dibujado con un motor propio en Canvas 2D, sin WebGL, para que también vaya bien en equipos sin tarjeta gráfica.

## Trabajar en ella

Necesitas Node 24.

```sh
npm ci && npm ci --prefix ../apps/desktop
npm run app                # la interfaz de la app, para incrustarla
npm run dev                # http://localhost:5173/diskspace/
npm run tipos && npm run lint && npm test
npm run build              # deja la web en dist/
npm run recorridos         # la prueba en Chromium: funciones, accesibilidad, enlaces y tamaños
npm run capturas -- <carpeta> 1440 900
```

Con otro navegador: `CHROMIUM=/ruta/al/navegador npm run recorridos`.

## De dónde salen los datos

| Qué | De dónde |
|---|---|
| Reglas y pendientes | `rules/` y `docs/PENDIENTE.md`, directamente |
| Cambios y descargas | `npm run actividad` los lee de Git y de las versiones publicadas |
| Órdenes de terminal | `src/datos/ordenes.ts`. Una prueba las compara con la ayuda real, `fuentes/ayuda.txt` |
| Salidas de terminal | `fuentes/terminal.txt`, grabadas en una carpeta inventada |
| Hoja de ruta | `src/datos/ruta.ts`. Se edita a mano |
| La app incrustada | `public/app/`: la interfaz de Diskspace con sus datos de ejemplo |

La app incrustada no se guarda en Git: se crea con `npm run app`. Si cambia la interfaz, renueva las capturas con `node scripts/capturas-app.mjs`.

## Publicar

`.github/workflows/web.yml` la comprueba y la publica en GitHub Pages con cada cambio en `main` y con cada versión nueva. En *Settings › Pages*, el origen tiene que ser **GitHub Actions**.

Licencia MIT o Apache 2.0, a elegir. Tipografías Archivo y Atkinson Hyperlegible, con licencia OFL ([textos](public/licencias.txt)).
