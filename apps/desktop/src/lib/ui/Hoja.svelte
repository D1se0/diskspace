<script lang="ts">
  // La página común de las secciones: título, explicación, y debajo su contenido.
  import type { Snippet } from 'svelte'
  import { app } from '../estado.svelte'
  import Rechazo from './Rechazo.svelte'

  let { titulo, entrada, clase = '', enfocar = true, fija = false, acciones, pie, children }: {
    titulo: string; entrada?: string; clase?: string; enfocar?: boolean
    /** El contenido se desplaza por su cuenta. */
    fija?: boolean
    acciones?: Snippet; pie?: Snippet; children: Snippet
  } = $props()
  let h: HTMLElement
  $effect(() => {
    if (enfocar) h.focus()
  })
</script>

<section class={['hoja', clase]} aria-labelledby="hoja-titulo">
  <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
  <div class={['cuerpo', { fija }]} role={fija ? undefined : 'region'} aria-labelledby={fija ? undefined : 'hoja-titulo'} tabindex={fija ? undefined : 0}>
    <header>
      <div>
        <h1 id="hoja-titulo" class="voz" tabindex="-1" bind:this={h}>{titulo}</h1>
        {#if entrada}<p class="entrada">{entrada}</p>{/if}
      </div>
      {#if acciones}<div class="mandos">{@render acciones()}</div>{/if}
    </header>
    {#if app.rechazo && !app.fichaDe && !(app.seleccion.size && app.bandejaAbierta)}<div class="fallo"><Rechazo /></div>{/if}
    {@render children()}
  </div>
  {#if pie}<footer>{@render pie()}</footer>{/if}
</section>

<style>
  .hoja { flex: 1; min-width: 0; min-height: 0; display: flex; flex-direction: column; }
  .cuerpo { flex: 1; min-height: 0; overflow-y: auto; padding: 22px 28px 40px; }
  .cuerpo.fija { overflow: visible; display: flex; flex-direction: column; padding: 22px 0 0; }
  .fija > header, .fija > .fallo { margin-left: 28px; margin-right: 28px; }
  .cuerpo:focus-visible { outline-offset: -3px; }
  header { display: flex; flex-wrap: wrap; justify-content: space-between; align-items: flex-start; gap: 10px 24px; max-width: 1200px; }
  h1 { font-size: clamp(24px, 2.6vw, 38px); font-weight: 520; line-height: 1.08; letter-spacing: -0.015em; }
  h1:focus-visible { outline: none; }
  .entrada { font-size: 16px; max-width: 46em; margin-top: 7px; }
  .mandos { display: flex; flex-wrap: wrap; align-items: center; gap: 6px 14px; }
  .fallo { margin-top: 14px; max-width: 620px; }
  footer { display: flex; flex-wrap: wrap; align-items: center; gap: 8px 20px; padding: 12px 28px; border-top: 1.5px solid var(--tinta); background: var(--superficie); }
  .hoja :global(.filas) { margin-top: 14px; border-top: 1.5px solid var(--tinta); max-width: 1200px; }
  .hoja :global(.filas > li) { border-bottom: 1px solid var(--linea); content-visibility: auto; contain-intrinsic-size: auto 84px; }
  .hoja :global(.nombre) { font-weight: 620; overflow-wrap: anywhere; }
  .hoja :global(.tenue) { color: var(--tenue); font-size: 13.5px; overflow-wrap: anywhere; }
  .hoja :global(.peso) { font-size: 17px; font-weight: 700; font-stretch: 88%; white-space: nowrap; text-align: right; }
  .hoja :global(:where(h2)) { font: 650 18px/1.3 var(--datos); }
  .hoja :global(.campo) { background: var(--superficie); color: inherit; font: inherit; border: 1.5px solid var(--linea-fuerte); border-radius: 3px; min-height: 40px; padding: 6px 10px; }
  .hoja :global(input[type='checkbox']), .hoja :global(input[type='radio']) { width: 18px; height: 18px; accent-color: var(--accion); margin: 0; flex: none; }
  .hoja :global(input[type='checkbox']:disabled:not(:checked)) { outline: 1px dashed var(--linea-fuerte); outline-offset: -1px; }
  .hoja :global(.nada) { font-size: 17px; margin-top: 26px; }
  @media (max-width: 1120px) { .cuerpo { padding: 16px 18px 30px; } .cuerpo.fija { padding: 16px 0 0; } .fija > header, .fija > .fallo { margin-left: 18px; margin-right: 18px; } footer { padding: 10px 18px; } }
  @media (max-height: 700px) { .entrada { font-size: 15px; } }
  @media (min-width: 2100px) and (min-height: 1100px) { .hoja { font-size: 18px; } .cuerpo { padding: 36px 40px; } .cuerpo.fija { padding: 36px 0 0; } header, .hoja :global(.filas) { max-width: 1600px; } .entrada { font-size: 19px; } .hoja :global(.tenue) { font-size: 16px; } }
  @media (max-width: 760px), (max-height: 460px) {
    .cuerpo, .cuerpo.fija { overflow: visible; }
    footer { position: sticky; bottom: 0; z-index: 2; gap: 4px 14px; padding: 8px 18px; }
  }
</style>
