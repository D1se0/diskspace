<script lang="ts">
  import { untrack } from 'svelte'
  import type { Reunion } from '../contrato/Reunion'
  import { app } from '../estado.svelte'
  import { mostrable, numero, tamano } from '../formato'
  import Hoja from './Hoja.svelte'
  import Muestra from './Muestra.svelte'

  const t = $derived(app.t)
  const l = $derived(app.t.objetivo)
  const HABITUALES = [5, 10, 20, 50, 100]
  let ancho = $state(0)
  let r = $state.raw<Reunion | null>(null)
  const vale = $derived(Number.isFinite(app.gigas) && app.gigas > 0)
  let peticion = 0
  $effect(() => {
    void app.version
    const mia = ++peticion
    const bytes = vale ? Math.round(app.gigas * 1e9) : 0
    // Mientras se escribe la cantidad no se calcula cada cifra.
    const espera = setTimeout(() => {
      if (bytes) void app.fuente.reunir(bytes).then((x) => mia === peticion && (r = x))
      else r = null
    }, untrack(() => r) ? 160 : 0)
    return () => clearTimeout(espera)
  })
  const b = (n: number) => tamano(n, app.idioma)
  const cifra = (n: number, maximo: boolean) => (maximo ? t.hasta(b(n)) : b(n))
  const llega = $derived(!!r && r.reunido >= r.objetivo)
  const total = $derived(r ? Math.max(r.objetivo, r.reunido) : 1)
  const largo = (n: number) => Math.max(5, (n / total) * ancho - 2)
  const resuelto = $derived(!!r && r.objetivo === Math.round(app.gigas * 1e9))
</script>

<Hoja titulo={l.titulo} entrada={l.entrada}>
  <form onsubmit={(e) => e.preventDefault()}>
    <label>{l.necesito} <input class="campo" type="number" min="0.1" max="100000" step="any" bind:value={app.gigas} aria-invalid={!vale} aria-describedby={vale ? undefined : 'no-vale'} /> {l.unidad}</label>
    <div class="habituales" role="group" aria-label={l.otras}>
      {#each HABITUALES as g (g)}<button type="button" aria-pressed={app.gigas === g} onclick={() => (app.gigas = g)}>{numero(g, app.idioma)}{'\u00A0'}{l.unidad}</button>{/each}
    </div>
  </form>
  {#if !vale}<p id="no-vale" class="nada">{l.noVale}</p>
  {:else if r}
    <div class="resultado" role="status">
      <h2 class="voz">{!r.elegidos.length ? l.nada : llega ? l.llega(cifra(r.reunido, r.esMaximo), r.elegidos.length, numero(r.elegidos.length, app.idioma)) : l.noLlega(cifra(r.reunido, r.esMaximo), b(r.objetivo))}</h2>
    </div>
    <div class="testigo" bind:clientWidth={ancho} aria-hidden="true">
      {#if ancho}
        <div class="nucleo">{#each r.elegidos as e (e.capa.id)}<Muestra textura={e.capa.veredicto} categoria={e.capa.categoria} clave="c{e.capa.id}" ancho={largo(e.capa.recuperable)} alto={46} />{/each}</div>
        <span class="meta" style:left="{Math.min(ancho - 2, (r.objetivo / total) * ancho)}px"></span>
        <span class="rotulo" style:right="{Math.max(0, ancho - (r.objetivo / total) * ancho)}px">{l.meta}: {b(r.objetivo)}</span>
      {/if}
    </div>
    {#if r.elegidos.length}
      <button class="boton principal" disabled={app.ocupada || !app.puedeRetirar || !resuelto} onclick={() => void app.preparar(() => app.fuente.planificar(r!.elegidos.map((e) => e.capa.id)))}>{app.preparando ? t.limpieza.preparando : t.limpieza.revisarBandeja}</button>
    {/if}
    {#if !llega && r.personal}<p class="aparte">{l.personal(b(r.personal))} <button class="enlace" onclick={() => { app.busqueda = `${app.idioma === 'en' ? 'verdict:you-decide size:>100MB' : 'veredicto:decide tamaño:>100MB'}`; void app.ir('buscar') }}>{l.verPersonal}</button></p>{/if}
    {#if r.conHerramienta}<p class="aparte">{l.herramienta(b(r.conHerramienta))}</p>{/if}
    {#if r.elegidos.length}<ul class="filas">
      {#each r.elegidos as e (e.capa.id)}
        {const n = $derived(mostrable(app.nombre(e.capa.nombre)))}
        <li>
          <Muestra textura={e.capa.veredicto} categoria={e.capa.categoria} clave="c{e.capa.id}" ancho={30} alto={42} grieta={e.capa.sinComprobar} />
          <div>
            <button class="nombre ver" title={t.verFicha} onclick={() => (app.fichaDe = e.capa)}><bdi>{n}</bdi></button>
            <p class="tenue"><bdi>{mostrable(e.ruta)}</bdi></p>
            <p><span class="oculto">{l.porque}: </span>{app.nombre(e.porque)}</p>
          </div>
          <p class="etiqueta"><span>{t.veredictos[e.capa.veredicto]}<span class="punto">{'\u00A0· '}</span></span><span>{l.costes[e.coste]}</span></p>
          <p class="peso voz">{cifra(e.capa.recuperable, e.capa.recuperableEsMaximo)}</p>
        </li>
      {/each}
    </ul>{/if}
  {/if}
</Hoja>

<style>
  form { display: flex; flex-wrap: wrap; align-items: center; gap: 10px 26px; margin-top: 18px; }
  label { font-size: 19px; font-weight: 600; }
  label .campo { width: 5.2em; font-size: 22px; font-weight: 700; text-align: right; margin: 0 4px; }
  .habituales { display: flex; flex-wrap: wrap; gap: 4px 6px; }
  .habituales button { background: none; border: 0; border-bottom: 2px solid transparent; min-height: 34px; padding: 4px 9px; }
  .habituales button:hover { border-color: var(--linea-fuerte); }
  .habituales button[aria-pressed='true'] { border-color: var(--tinta); font-weight: 650; }
  .resultado { margin-top: 24px; max-width: 1200px; }
  .resultado h2 { font: 560 clamp(20px, 1.9vw, 27px)/1.2 var(--voz); }
  .testigo { position: relative; max-width: 1200px; height: 78px; padding-top: 24px; margin: 8px 0 14px; }
  .nucleo { display: flex; gap: 2px; height: 46px; background: color-mix(in srgb, var(--linea) 35%, transparent); overflow: hidden; }
  .meta { position: absolute; top: 4px; bottom: 0; border-left: 2px solid var(--tinta); }
  .rotulo { position: absolute; top: 0; padding-right: 7px; font-size: 13.5px; font-weight: 600; white-space: nowrap; }
  .aparte { margin-top: 12px; max-width: 48em; }
  li { display: grid; grid-template-columns: 30px minmax(0, 1fr) 190px minmax(86px, auto); gap: 14px; align-items: start; padding: 11px 0; }
  .ver { background: none; border: 0; padding: 0; text-align: left; }
  .ver:hover { text-decoration: underline; }
  .etiqueta { font-size: 14px; line-height: 1.35; }
  .etiqueta > span { display: block; }
  .punto { display: none; }
  @media (max-width: 1120px) { li { grid-template-columns: 30px minmax(0, 1fr) auto; } li { row-gap: 2px; } .etiqueta { grid-column: 2; grid-row: 2; } .etiqueta > span, .punto { display: inline; }  .resultado { margin-top: 14px; } }
  @media (min-width: 2100px) and (min-height: 1100px) { .testigo, .resultado { max-width: 1600px; } }
  @media (forced-colors: active) { .habituales button { border: 0; } .habituales button[aria-pressed='true'] { outline: 3px solid Highlight; outline-offset: -3px; } }
</style>
