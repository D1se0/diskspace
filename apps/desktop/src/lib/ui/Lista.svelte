<script lang="ts">
  import { tick } from 'svelte'
  import type { Capa } from '../contrato/Capa'
  import type { Orden } from '../datos/fuente'
  import { app, seleccionable } from '../estado.svelte'
  import { edad, fecha, mostrable, numero, tamano } from '../formato'
  import Muestra from './Muestra.svelte'

  export interface Fila { capa: Capa; lugar?: string; linaje?: number[] }
  export interface Tramo { orden: Orden; desc: boolean; desde: number; cuantos: number }
  /** Sin `pedir`, enseña lo que contiene la capa abierta. `clave` cambia cuando hay que volver a pedir. */
  let { pedir, clave = '', nombre, nada }: { pedir?: (q: Tramo) => Promise<{ total: number; filas: Fila[] }>; clave?: string; nombre?: string; nada?: string } = $props()

  const ALTO = 48
  const BLOQUE = 100
  /** Los navegadores limitan la altura de un elemento: a partir de aquí se comprime el recorrido. */
  const MAXIMO = 6_000_000
  const t = $derived(app.t)
  const paso = $derived(app.camino.at(-1))
  const id = $derived(pedir ? 0 : (paso?.id ?? 0))
  const base = $derived(pedir ? 0 : (paso?.desde ?? 0))
  let orden = $state<Orden>('enDisco')
  let desc = $state(true)
  let total = $state(-1)
  let bloques = $state.raw<Map<number, Fila[]>>(new Map())
  let caja = $state<HTMLElement>()
  let rejilla = $state<HTMLElement>()
  let alto = $state(400)
  let util = $state(0)
  let entera = $state(0)
  let arriba = $state(0)
  let marcada = $state(0)
  let peticion = 0

  // El sedimento fino se define por tamaño: dentro de él solo cabe ese orden.
  const ord = $derived(base ? 'enDisco' : orden)
  const real = $derived(Math.max(0, total) * ALTO)
  const virtual = $derived(Math.min(real, MAXIMO))
  const factor = $derived(virtual > alto ? (real - alto) / (virtual - alto) : 1)
  const primera = $derived(Math.max(0, Math.floor((arriba * factor) / ALTO) - 4))
  const cuantas = $derived(Math.ceil(alto / ALTO) + 9)
  const filas = $derived(Array.from({ length: Math.max(0, Math.min(cuantas, total - primera)) }, (_, i) => primera + i))
  const filaEn = (i: number) => bloques.get(Math.floor(i / BLOQUE))?.[i % BLOQUE]
  function capaEn(i: number): Capa | undefined {
    const f = filaEn(i)
    if (f?.linaje) app.situar(f.capa, f.linaje)
    return f?.capa
  }

  $effect(() => {
    void [id, base, ord, desc, app.filtro, app.version, clave]
    peticion++
    bloques = new Map()
    total = -1
    arriba = 0
    marcada = 0
    if (caja) caja.scrollTop = 0
    void traer(0)
  })
  $effect(() => {
    if (total < 0) return
    for (let b = Math.floor(primera / BLOQUE); b <= Math.floor((primera + cuantas) / BLOQUE); b++) if (!bloques.has(b) && b * BLOQUE < total) void traer(b)
  })
  const pedidos = new Set<string>()
  async function traer(b: number): Promise<void> {
    const mia = peticion
    const k = `${mia}:${b}`
    if (pedidos.has(k)) return
    pedidos.add(k)
    const q = { orden: ord, desc: base ? true : desc, desde: base + b * BLOQUE, cuantos: BLOQUE }
    const p = pedir ? await pedir(q) : await app.fuente.hijos(id, { ...q, veredicto: app.filtro }).then((x) => ({ total: x.total, filas: x.capas.map((capa): Fila => ({ capa })) }))
    pedidos.delete(k)
    if (mia !== peticion) return
    total = Math.max(0, p.total - base)
    const m = new Map(bloques)
    if (m.size > 30) m.delete(m.keys().next().value!)
    m.set(b, p.filas)
    bloques = m
  }

  const COLUMNAS: { clave: Orden | 'veredicto'; texto: () => string }[] = [
    { clave: 'nombre', texto: () => t.nombre }, { clave: 'veredicto', texto: () => t.veredicto }, { clave: 'enDisco', texto: () => t.enDisco },
    { clave: 'recuperable', texto: () => t.recuperable }, { clave: 'elementos', texto: () => t.contiene }, { clave: 'fecha', texto: () => t.fecha },
  ]
  function ordenar(o: Orden): void {
    if (orden === o) desc = !desc
    else [orden, desc] = [o, o !== 'nombre']
  }
  const parada = $derived(filas.includes(marcada))
  const filaDom = () => document.getElementById(`fila-${marcada}`)
  /** El foco va a la fila marcada: así cualquier lector de pantalla la anuncia. */
  function enfocar(): void {
    void tick().then(() => (filaDom() ?? rejilla)?.focus({ preventScroll: true }))
  }
  // Al desplazar con la rueda, la fila con el foco puede salir de la vista.
  let dentro = false
  $effect(() => {
    void filas
    if (dentro && document.activeElement === document.body) rejilla?.focus({ preventScroll: true })
  })
  $effect(() => {
    if (!pedir && app.camino.length) enfocar()
  })
  function abrir(c: Capa): void {
    if (c.hijos) void (pedir ? app.abrirDesde(c) : app.abrir(c)).then(enfocar)
    else app.fichaDe = c
  }
  function tecla(ev: KeyboardEvent): void {
    if (ev.target !== rejilla && !(ev.target as HTMLElement).classList.contains('fila')) return
    const salto = { ArrowDown: 1, ArrowUp: -1, PageDown: 10, PageUp: -10, Home: -Infinity, End: Infinity }[ev.key]
    const c = capaEn(marcada)
    if (salto !== undefined) {
      ev.preventDefault()
      marcada = Math.max(0, Math.min(total - 1, marcada + salto))
      const y = marcada * ALTO
      const vista = arriba * factor
      if (y < vista) caja!.scrollTop = y / factor
      else if (y + ALTO > vista + alto) caja!.scrollTop = (y + ALTO - alto) / factor
      // El aviso de desplazamiento llega tarde: la fila tiene que existir ya.
      arriba = caja!.scrollTop
      enfocar()
    } else if (!c) return
    else if (ev.key === 'Enter') abrir(c)
    else if (ev.key === ' ') {
      ev.preventDefault()
      app.alternar(c)
    } else if (ev.key.toLowerCase() === 'i') app.fichaDe = c
  }
</script>

<div class="lista" role="grid" tabindex={parada ? -1 : 0} aria-label={nombre ?? t.lista}
  bind:this={rejilla} onkeydown={tecla} onfocusin={() => (dentro = true)} onfocusout={(e) => { if (e.relatedTarget) dentro = false }} aria-rowcount={total + 1} aria-colcount={7}>
  <div class="fila cabecera" role="row" aria-rowindex={1} style:padding-right="{8 + entera - util}px">
    <span role="columnheader"><span class="oculto">{t.bandeja}</span></span>
    {#each COLUMNAS as col (col.clave)}
      <span role="columnheader" class={col.clave} aria-sort={col.clave === ord ? (desc || base ? 'descending' : 'ascending') : undefined}>
        {#if col.clave !== 'veredicto' && !base}
          {const o = $derived(col.clave)}
          <button aria-label={t.ordenar(col.texto())} onclick={() => ordenar(o)}>
            {col.texto()}
            {#if ord === o}<svg viewBox="0 0 10 10" width="10" height="10" aria-hidden="true"><path d={desc ? 'M1 3l4 5 4-5' : 'M1 7l4-5 4 5'} fill="none" stroke="currentColor" stroke-width="1.8" /></svg>{/if}
          </button>
        {:else}{col.texto()}{/if}
      </span>
    {/each}
  </div>
  <div class="caja" role="rowgroup" bind:this={caja} bind:clientHeight={alto} bind:clientWidth={util} bind:offsetWidth={entera} onscroll={() => (arriba = caja!.scrollTop)}>
    {#if total === 0}<p class="nada">{nada ?? (app.filtro ? t.listaVacia : t.titularVacio)}</p>{/if}
    <div style:height="{virtual}px" class="recorrido" role="presentation">
      {#each filas as i (i)}
        {const c = $derived(capaEn(i))}
        {const lugar = $derived(filaEn(i)?.lugar)}
        <div class={['fila', { marcada: i === marcada, dentro: c && app.enBandeja(c) !== null }]} role="row" id="fila-{i}" aria-rowindex={i + 2} tabindex={i === marcada ? 0 : -1} aria-selected={!!c && app.enBandeja(c) !== null}
          style:transform="translateY({i * ALTO - arriba * factor + arriba}px)">
          {#if c}
            {const n = $derived(mostrable(app.nombre(c.nombre)))}
            <span role="gridcell" class="marca">
              {#if seleccionable(c)}<input type="checkbox" tabindex="-1" checked={app.enBandeja(c) !== null} aria-label="{t.seleccionar}: {n}" onclick={(e) => { e.preventDefault(); marcada = i; const x = c; queueMicrotask(() => app.alternar(x)) }} />{/if}
            </span>
            <span role="gridcell" class="nombre"><button tabindex="-1" title={n} onclick={() => { marcada = i; app.fichaDe = c }} ondblclick={() => abrir(c)}><bdi>{n}</bdi>{#if lugar}<span class="lugar" title={mostrable(lugar)}><span class="oculto">{t.buscar.dentroDe} </span><bdi>{mostrable(lugar)}</bdi></span>{/if}</button>
              {#if c.hijos}<button class="entrar" tabindex="-1" aria-label="{t.abrir}: {n}" onclick={() => abrir(c)}><svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true"><path d="M5 2l6 6-6 6" fill="none" stroke="currentColor" stroke-width="1.8" /></svg></button>{/if}
            </span>
            <span role="gridcell" class="veredicto"><Muestra textura={c.veredicto} categoria={c.categoria} clave="c{c.id}" ancho={24} alto={32} grieta={c.sinComprobar} /><span>{t.veredictos[c.veredicto]}</span></span>
            <span role="gridcell" class="enDisco">{tamano(c.enDisco, app.idioma)}</span>
            <span role="gridcell" class="recuperable">{!seleccionable(c) ? '—' : c.recuperableEsMaximo ? t.hasta(tamano(c.recuperable, app.idioma)) : tamano(c.recuperable, app.idioma)}</span>
            <span role="gridcell" class="elementos">{t.elementos(c.elementos, numero(c.elementos, app.idioma))}</span>
            <span role="gridcell" class="fecha" title="{t.origenes[c.origenFecha]}: {fecha(c.fecha, app.idioma)}">{edad(c.fecha, app.ahora, app.idioma)}</span>
          {:else}<span></span><span role="gridcell" class="tenue">{t.cargando}</span>{/if}
        </div>
      {/each}
    </div>
  </div>
</div>

<style>
  .lista { flex: 1; min-height: 0; display: flex; flex-direction: column; container-type: inline-size; margin: 0 20px 16px; border-top: 1.5px solid var(--tinta); border-bottom: 1.5px solid var(--tinta); }
  .fila { display: grid; grid-template-columns: 34px minmax(170px, 1fr) minmax(150px, 220px) 112px 116px 132px 122px; align-items: center; column-gap: 14px; height: 48px; padding: 0 8px; }
  .cabecera { height: 40px; font-size: 13px; color: var(--tenue); font-weight: 600; border-bottom: 1px solid var(--linea-fuerte); }
  .cabecera button { background: none; border: 0; padding: 4px 0; font-weight: 600; color: inherit; display: inline-flex; align-items: center; gap: 5px; text-align: inherit; line-height: 1.1; max-width: 100%; }
  .fila.cabecera > * { white-space: normal; min-width: 0; overflow-wrap: anywhere; }
  .cabecera svg { flex: none; }
  .cabecera button:hover { color: var(--tinta); }
  .caja { flex: 1; overflow-y: scroll; min-height: 0; position: relative; contain: strict; }
  .recorrido { position: relative; overflow: hidden; }
  .recorrido .fila { position: absolute; inset: 0 0 auto; border-bottom: 1px solid var(--linea); }
  .recorrido .fila:hover { background: var(--superficie); }
  .fila:focus-visible { outline-offset: -3px; }
  :is(.lista, .fila):focus-visible.marcada, .lista:focus-visible .marcada { box-shadow: inset 4px 0 0 var(--foco); background: var(--superficie); }
  .dentro .nombre { text-decoration: underline dashed; text-underline-offset: 4px; }
  .enDisco, .recuperable, .elementos, .fecha { text-align: right; white-space: nowrap; }
  .nombre { display: flex; align-items: center; min-width: 0; gap: 4px; }
  .nombre button { background: none; border: 0; padding: 6px 0; font-weight: 550; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; text-align: left; }
  .nombre .entrar { flex: none; width: 30px; height: 30px; display: grid; place-items: center; padding: 0; }
  .veredicto { display: flex; align-items: center; gap: 10px; font-size: 14px; line-height: 1.15; }
  .lugar { display: block; font-weight: 400; font-size: 13px; line-height: 1.25; color: var(--tenue); overflow: hidden; text-overflow: ellipsis; }
  .marca { display: grid; place-items: center; }
  input { width: 18px; height: 18px; accent-color: var(--accion); margin: 0; }
  .nada { padding: 32px 8px; font-size: 17px; }
  .tenue { color: var(--tenue); }
  @container (max-width: 1040px) {
    .fila { grid-template-columns: 30px minmax(130px, 1fr) minmax(128px, 170px) 116px 112px; column-gap: 10px; }
    .elementos, .recuperable { display: none; }
  }
  @container (max-width: 580px) {
    .fila { grid-template-columns: 24px minmax(90px, 1fr) 94px 96px; column-gap: 8px; }
    .fecha { display: none; }
    .recorrido .veredicto > :global(:first-child) { display: none; }
    .veredicto { font-size: 13px; }
  }
  @media (max-width: 760px), (max-height: 460px) { .lista { flex: none; height: max(270px, 80vh); } }
</style>
