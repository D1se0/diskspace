// Anota los últimos cambios del código y las versiones publicadas, para la hoja de ruta y las descargas.
import { execFileSync } from 'node:child_process'
import { writeFileSync } from 'node:fs'

const REPO = process.env.GITHUB_REPOSITORY ?? 'D1se0/diskspace'
const cambios = execFileSync('git', ['log', '-12', '--no-merges', '--date=format:%d-%m-%Y', '--format=%H%x09%ad%x09%s'], { encoding: 'utf8' }).trim().split('\n').map((l) => { const [huella, fecha, ...t] = l.split('\t'); return { huella, fecha, texto: t.join(' ') } })
const r = await fetch(`https://api.github.com/repos/${REPO}/releases?per_page=10`, { headers: { accept: 'application/vnd.github+json', 'user-agent': 'web', ...(process.env.GITHUB_TOKEN ? { authorization: `Bearer ${process.env.GITHUB_TOKEN}` } : {}) } })
// Sin esta respuesta la web diría que no hay descargas: mejor no publicarla.
if (!r.ok) throw new Error(`GitHub responde ${r.status} al pedir las versiones`)
const versiones = (await r.json()).filter((v) => !v.draft && !v.prerelease).map((v) => ({ nombre: v.tag_name, fecha: v.published_at.slice(0, 10), direccion: v.html_url, archivos: v.assets.map((a) => ({ nombre: a.name, mb: Math.round(a.size / 1e5) / 10, direccion: a.browser_download_url })) }))
writeFileSync(new URL('../fuentes/actividad.json', import.meta.url), JSON.stringify({ cambios, versiones }, null, 1))
console.log(`${cambios.length} cambios, ${versiones.length} versiones`)
