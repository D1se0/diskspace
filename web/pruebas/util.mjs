import { readFile } from 'node:fs/promises'
import { createServer } from 'node:http'
import { extname, join, normalize } from 'node:path'
import { chromium } from 'playwright-core'

const TIPOS = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript', '.css': 'text/css', '.woff2': 'font/woff2', '.webp': 'image/webp', '.svg': 'image/svg+xml', '.png': 'image/png', '.xml': 'application/xml', '.txt': 'text/plain' }
export const BASE = process.env.BASE ?? '/diskspace/'

/** Sirve una carpeta igual que GitHub Pages: bajo su base, con index.html y 404.html. */
export async function servir(raiz = new URL('../dist/', import.meta.url).pathname, base = BASE) {
  const s = createServer(async (q, r) => {
    const ruta = normalize(decodeURIComponent(new URL(q.url, 'http://x').pathname))
    const dentro = ruta.startsWith(base) ? ruta.slice(base.length) : null
    const responder = async (f, estado = 200) => { const b = await readFile(join(raiz, f)); r.writeHead(estado, { 'content-type': TIPOS[extname(f)] ?? 'application/octet-stream' }); r.end(b) }
    try {
      if (dentro === null) throw new Error('fuera')
      await responder(dentro === '' || dentro.endsWith('/') ? `${dentro}index.html` : dentro)
    } catch {
      await responder('404.html', 404).catch(() => { r.statusCode = 404; r.end() })
    }
  })
  await new Promise((ok) => s.listen(0, '127.0.0.1', ok))
  return { url: `http://127.0.0.1:${s.address().port}${base}`, cerrar: () => s.close() }
}
export const abrir = () => chromium.launch({ executablePath: process.env.CHROMIUM ?? '/usr/bin/chromium', args: ['--no-sandbox', '--force-color-profile=srgb'] })
