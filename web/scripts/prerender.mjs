// Escribe cada página como HTML completo: se lee sin JavaScript y los buscadores la entienden.
import { mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { dirname } from 'node:path'
import { pintar, rutas } from '../.servidor/servidor.js'

const dist = new URL('../dist/', import.meta.url)
const molde = readFileSync(new URL('index.html', dist), 'utf8')
const SITIO = process.env.SITIO ?? 'https://d1se0.github.io/diskspace/'
const esc = (s) => s.replaceAll('&', '&amp;').replaceAll('"', '&quot;').replaceAll('<', '&lt;')
for (const r of rutas) {
  const dir = SITIO + r.archivo.replace(/index\.html$/, '')
  const cabeza = r.pagina === '404' ? '<meta name="robots" content="noindex" />' : [`<link rel="canonical" href="${dir}" />`, `<meta property="og:type" content="website" />`, `<meta property="og:title" content="${esc(r.titulo)}" />`, `<meta property="og:description" content="${esc(r.descripcion)}" />`, `<meta property="og:url" content="${dir}" />`, `<meta property="og:image" content="${SITIO}tarjeta.png" />`, `<meta property="og:locale" content="es_ES" />`, `<meta name="twitter:card" content="summary_large_image" />`].join('\n    ')
  const html = molde
    .replace('<html lang="es">', `<html lang="es" data-pagina="${r.pagina}">`)
    .replace(/<title>.*?<\/title>/, () => `<title>${esc(r.titulo)}</title>`)
    .replace('name="description" content=""', () => `name="description" content="${esc(r.descripcion)}"`)
    .replace('<!--cabeza-->', () => cabeza)
    .replace('<!--cuerpo-->', () => pintar(r.pagina))
  const f = new URL(r.archivo, dist)
  mkdirSync(dirname(f.pathname), { recursive: true })
  writeFileSync(f, html)
}
writeFileSync(new URL('sitemap.xml', dist), `<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">${rutas.filter((r) => r.pagina !== '404').map((r) => `<url><loc>${SITIO}${r.archivo.replace(/index\.html$/, '')}</loc></url>`).join('')}</urlset>\n`)
rmSync(new URL('../.servidor/', import.meta.url), { recursive: true })
console.log(`${rutas.length} páginas escritas`)
