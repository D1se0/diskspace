// Convierte los documentos del repositorio en los datos que usa la web.
import { existsSync, readFileSync, writeFileSync } from 'node:fs'
import { parse } from 'smol-toml'

const leer = (f) => readFileSync(new URL(`../../${f}`, import.meta.url), 'utf8')
const textos = parse(leer('rules/textos.toml'))

/** Lo que en la app cambia según el caso, dicho en general. */
const poner = (s, r) => s.replace(' ({app})', '').replace('{app}', () => (r.app ?? '').replace(' ({nombre})', '')).replaceAll('{app}', r.app ?? '').replaceAll('{cmd}', r.cmd ?? '').replaceAll('{nombre}', 'cada programa').replaceAll('{n}', 'varios')

function reglas() {
  return ['desarrollo', 'sistema'].flatMap((grupo) => parse(leer(`rules/${grupo}.toml`)).rule.map((r) => {
    const t = textos[r.text]?.es
    if (!t) throw new Error(`La regla ${r.id} usa un texto que no existe: ${r.text}`)
    const m = r.match ?? {}
    const sistemas = m.paths ? Object.keys(m.paths) : ['all']
    return {
      id: r.id, grupo, app: r.app ?? '', categoria: r.category, veredicto: r.base_verdict, fuente: r.source ?? null, cita: r.quote ?? null,
      verificada: r.verified !== false, sistemas: sistemas.includes('all') ? ['linux', 'macos', 'windows'] : sistemas,
      rutas: m.paths ? Object.entries(m.paths).flatMap(([s, v]) => v.map((ruta) => ({ s, ruta }))) : [],
      carpeta: m.dir_name ?? null, vecinos: [m.requires_sibling, m.requires_any_sibling].flat().filter(Boolean), dentro: [m.requires_inside].flat().filter(Boolean),
      extensiones: m.extensions ?? [], frenos: r.blockers ?? {}, orden: r.action?.command?.join(' ') ?? null,
      nombre: poner(t.name, r).trim().replace(/^cada programa$/, 'Programas instalados'), que: poner(t.what, r), siBorro: poner(t.if_deleted, r).replace(/^c/, 'C'), recuperar: poner(t.recover, r), quien: poner(t.owner, r),
    }
  }))
}

/** Un Markdown mínimo: secciones `##` con sus puntos. */
function secciones(md) {
  const v = []
  for (const l of md.split('\n')) {
    if (l.startsWith('## ')) v.push({ titulo: l.slice(3).trim(), puntos: [] })
    else if (l.startsWith('- ') && v.length) v.at(-1).puntos.push(l.slice(2).trim())
    else if (/^ {2,}\S/.test(l) && v.at(-1)?.puntos.length) v.at(-1).puntos.push(`${v.at(-1).puntos.pop()} ${l.trim()}`)
  }
  return v.filter((s) => s.puntos.length)
}

function terminal() {
  const v = []
  for (const trozo of leer('web/fuentes/terminal.txt').split(/^§ /m).slice(1)) {
    const [orden, ...resto] = trozo.split('\n')
    const cuerpo = resto.join('\n')
    const fin = cuerpo.match(/^¶ (\d+)\s*$/m)
    v.push({ orden: orden.trim(), salida: cuerpo.replace(/^¶ \d+\s*$/m, '').replace(/\s+$/, ''), codigo: fin ? Number(fin[1]) : 0 })
  }
  return v
}

const actividad = existsSync(new URL('../fuentes/actividad.json', import.meta.url)) ? JSON.parse(leer('web/fuentes/actividad.json')) : { cambios: [], versiones: [] }
const cambios = secciones(leer('CHANGELOG.md'))
const datos = { version: cambios[0].titulo.replace(/[^\d.].*$/, ''), reglas: reglas(), cambios, pendiente: secciones(leer('docs/PENDIENTE.md')), terminal: terminal(), actividad }
writeFileSync(new URL('../src/datos/generado.json', import.meta.url), JSON.stringify(datos))
console.log(`${datos.reglas.length} reglas, ${cambios.length} versiones, ${datos.pendiente.reduce((n, s) => n + s.puntos.length, 0)} pendientes, ${datos.terminal.length} salidas de terminal`)
