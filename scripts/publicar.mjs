#!/usr/bin/env node
// Uso:
//   publicar.mjs ajustes > archivo.json        ajustes de Tauri para una versión publicable
//   publicar.mjs comprobar vX.Y.Z              la etiqueta y todas las versiones coinciden
//   publicar.mjs notas                         sección de CHANGELOG.md de esta versión
//   publicar.mjs novedad <carpeta> <dirección>  escribe latest.json con los paquetes firmados
// `ajustes` lee DISKSPACE_ACTUALIZACIONES (dirección https de latest.json) y
// DISKSPACE_CLAVE_PUBLICA. Sin ellas, la app se compila sin actualizaciones.
import { readdirSync, readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'

const raiz = fileURLToPath(new URL('../', import.meta.url))
const version = JSON.parse(readFileSync(join(raiz, 'apps/desktop/src-tauri/tauri.conf.json'), 'utf8')).version
const falla = (m) => { console.error(m); process.exit(1) }
const [orden, carpeta, base] = process.argv.slice(2)
const lee = (f) => readFileSync(join(raiz, f), 'utf8')
function notas() {
  const trozo = lee('CHANGELOG.md').split(/^## /m).find((x) => x.split('\n', 1)[0].trim() === version)
  if (!trozo?.slice(version.length).trim()) falla(`CHANGELOG.md no tiene la sección ${version}`)
  return trozo.slice(version.length).trim()
}

if (orden === 'ajustes') {
  const { DISKSPACE_ACTUALIZACIONES: direccion, DISKSPACE_CLAVE_PUBLICA: clave, TAURI_SIGNING_PRIVATE_KEY: firma } = process.env
  const v = [direccion, clave, firma].filter(Boolean).length
  if (v && v < 3) falla('Faltan datos: hacen falta DISKSPACE_ACTUALIZACIONES, DISKSPACE_CLAVE_PUBLICA y TAURI_SIGNING_PRIVATE_KEY, o ninguna.')
  if (v && !direccion.startsWith('https://')) falla('La dirección de actualizaciones tiene que ser https.')
  const { DISKSPACE_WIN_HUELLA: huella, DISKSPACE_WIN_SELLO: sello, DISKSPACE_WIN_ORDEN: signCommand } = process.env
  const windows = signCommand ? { signCommand } : huella ? { certificateThumbprint: huella, timestampUrl: sello } : {}
  console.log(JSON.stringify({
    bundle: { ...(v ? { createUpdaterArtifacts: true } : {}), windows },
    ...(v ? { plugins: { updater: { pubkey: clave, endpoints: [direccion] } } } : {}),
  }))
} else if (orden === 'comprobar') {
  const versiones = {
    'la etiqueta': carpeta?.replace(/^v/, ''),
    'Cargo.toml': /^version = "(.+)"/m.exec(lee('Cargo.toml'))?.[1],
    'package.json': JSON.parse(lee('apps/desktop/package.json')).version,
  }
  for (const [donde, v] of Object.entries(versiones)) if (v !== version) falla(`${donde} dice ${v} y tauri.conf.json dice ${version}`)
  notas()
  console.log(`Versión ${version} lista`)
} else if (orden === 'notas') console.log(notas())
else if (orden === 'novedad' && carpeta && base) {
  const notes = notas()
  // Cada paquete solo se sustituye por otro igual.
  const TIPOS = [[/_amd64\.AppImage$/, 'linux-x86_64-appimage'], [/_amd64\.deb$/, 'linux-x86_64-deb'], [/\.x86_64\.rpm$/, 'linux-x86_64-rpm'],
    [/_x64-setup\.exe$/, 'windows-x86_64-nsis'], [/_arm64-setup\.exe$/, 'windows-aarch64-nsis'], [/\.app\.tar\.gz$/, ['darwin-x86_64-app', 'darwin-aarch64-app']]]
  const platforms = {}
  const archivos = readdirSync(carpeta)
  for (const f of archivos) {
    const tipo = TIPOS.find(([r]) => r.test(f))
    if (!tipo) continue
    if (!f.endsWith('.app.tar.gz') && !f.includes(version)) falla(`${f} no es de la versión ${version}`)
    if (!archivos.includes(`${f}.sig`)) falla(`${f} no está firmado`)
    const signature = readFileSync(join(carpeta, `${f}.sig`), 'utf8').trim()
    for (const k of [tipo[1]].flat()) platforms[k] = { signature, url: `${base.replace(/\/$/, '')}/${encodeURIComponent(f)}` }
  }
  if (!Object.keys(platforms).length) falla('No hay ningún paquete firmado en esa carpeta.')
  writeFileSync(join(carpeta, 'latest.json'), JSON.stringify({ version, notes, pub_date: new Date().toISOString(), platforms }, null, 2))
  console.log(Object.keys(platforms).join('\n'))
} else falla('Uso: publicar.mjs ajustes | comprobar <etiqueta> | notas | novedad <carpeta> <dirección>')
