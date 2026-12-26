import type { Idioma } from './i18n'

const local = (i: Idioma) => (i === 'en' ? 'en-GB' : 'es-ES')
const UNIDADES = ['B', 'kB', 'MB', 'GB', 'TB', 'PB']
const cache = new Map<string, Intl.NumberFormat>()

/** En Mac los atajos van con Cmd. */
export const MANDO = navigator.platform.startsWith('Mac') ? 'Meta' : 'Control'

export function numero(n: number, i: Idioma, decimales = 0): string {
  const k = `${i}${decimales}`
  let f = cache.get(k)
  if (!f) cache.set(k, (f = new Intl.NumberFormat(local(i), { maximumFractionDigits: decimales, useGrouping: 'always' })))
  return f.format(n)
}

/** Tamaño en unidades decimales, con una cifra decimal por debajo de 100. */
export function tamano(bytes: number, i: Idioma): string {
  let u = 0
  let v = bytes
  while (v >= 999.5 && u < UNIDADES.length - 1) {
    v /= 1000
    u++
  }
  return `${numero(v, i, u === 0 || v >= 99.95 ? 0 : 1)}\u00A0${UNIDADES[u]}`
}

export function fecha(ms: number, i: Idioma): string {
  return new Intl.DateTimeFormat(local(i), { day: 'numeric', month: 'short', year: 'numeric', timeZone: 'UTC' }).format(ms)
}

export function hora(ms: number, i: Idioma): string {
  return new Intl.DateTimeFormat(local(i), { day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit' }).format(ms)
}

/** Antigüedad aproximada en la unidad más natural. */
export function edad(ms: number, ahora: number, i: Idioma): string {
  const dias = Math.max(0, Math.round((ahora - ms) / 86_400_000))
  const f = new Intl.RelativeTimeFormat(local(i), { numeric: dias < 2 ? 'auto' : 'always' })
  if (dias < 45) return f.format(-dias, 'day')
  if (dias < 365) return f.format(-Math.round(dias / 30.4), 'month')
  return f.format(-Math.round(dias / 365), 'year')
}

/**
 * Hace visible lo que un nombre de archivo podría esconder: controles, saltos
 * de línea y marcas bidireccionales que alteran el orden de lectura.
 */
export function mostrable(nombre: string): string {
  return nombre.replace(/[\u0000-\u001F\u007F-\u009F\u200E\u200F\u061C\u202A-\u202E\u2066-\u2069]/g, (c) => `⟨${c.codePointAt(0)!.toString(16).toUpperCase().padStart(4, '0')}⟩`)
}
