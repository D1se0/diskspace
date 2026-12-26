<script lang="ts">
  import { tick } from 'svelte'
  import type { Capa } from '../contrato/Capa'
  import type { Ficha } from '../contrato/Ficha'
  import type { Programa } from '../contrato/Programa'
  import { app } from '../estado.svelte'
  import { mostrable } from '../formato'

  /** Explica quién necesita la capa y, si la persona lo acepta, quita el bloqueo. */
  let { capa, ficha }: { capa: Capa; ficha: Ficha } = $props()
  const l = $derived(app.t.desbloqueo)
  let abierto = $state(false)
  let probando = $state(false)
  let programas = $state.raw<Programa[]>([])
  let panel = $state<HTMLElement>()
  const motivos = $derived(ficha.evidencias.filter((e) => e.estado === 'en-contra' && e.tipo in l.riesgos))
  const cerrables = $derived(programas.filter((p) => p.cerrable))

  async function abrir(): Promise<void> {
    abierto = true
    await tick()
    panel?.focus()
  }
  async function quitar(cerrar: number[] = []): Promise<void> {
    if (probando) return
    probando = true
    programas = (await app.liberar(capa, cerrar)) ?? []
    probando = false
    await tick()
    panel?.focus()
  }
</script>

{#if !abierto}
  <p class="tenue">{l.porque}</p>
  <button class="boton principal" disabled={app.ocupada || !app.puedeRetirar} onclick={abrir}>{l.quitar}…</button>
{:else}
  <div class="panel" role="group" aria-labelledby="desbloqueo-titulo" tabindex="-1" bind:this={panel}>
    {#if programas.length}
      <h3 id="desbloqueo-titulo">{l.abierto}</h3>
      <ul>{#each programas as p, i (i)}<li><strong><bdi>{mostrable(p.nombre) || l.sinNombre}</bdi></strong>{#if !p.cerrable}{' '}<span class="tenue">{l.aMano}</span>{/if}</li>{/each}</ul>
      <p>{cerrables.length ? l.guarda : l.cierralo}</p>
      {#if cerrables.length}<button class="boton principal" disabled={probando} onclick={() => quitar(cerrables.map((p) => p.id))}>{probando ? l.cerrando : l.cerrar(cerrables.length)}</button>{/if}
      <button class="boton" disabled={probando} onclick={() => quitar()}>{l.otraVez}</button>
    {:else}
      <h3 id="desbloqueo-titulo">{l.titulo}</h3>
      <ul>
        {#each motivos as e (e.tipo)}<li>{l.riesgos[e.tipo]}{#if e.detalle}<span class="tenue detalle"><bdi>{mostrable(app.nombre(e.detalle))}</bdi></span>{/if}</li>{/each}
        {#if !motivos.length}<li>{l.dentro}</li>{/if}
      </ul>
      <p>{l.despues}</p>
      <button class="boton principal" disabled={probando} onclick={() => quitar()}>{probando ? l.probando : l.quitar}</button>
    {/if}
    <button class="boton" disabled={probando} onclick={() => { abierto = false; programas = [] }}>{l.dejar}</button>
  </div>
{/if}

<style>
  .panel { flex: 1 1 100%; display: flex; flex-wrap: wrap; gap: 8px; max-height: 46vh; overflow-y: auto; border: 1.5px solid var(--cinabrio); border-radius: 3px; padding: 10px 14px 12px; }
  .panel:focus-visible { outline: none; }
  .panel > h3, .panel > p, .panel > ul { flex: 1 1 100%; margin: 0; }
  .panel .boton { flex: 1 1 auto; }
  h3 { font-size: 15px; font-weight: 640; }
  ul { padding-left: 1.1em; list-style: disc; }
  li { padding: 2px 0; font-size: 14.5px; }
  .detalle { display: block; font-size: 13.5px; overflow-wrap: anywhere; }
  .tenue { color: var(--tenue); }
</style>
