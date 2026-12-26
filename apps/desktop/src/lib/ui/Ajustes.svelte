<script lang="ts">
  import { app, TAMANOS } from '../estado.svelte'
  import { mostrable } from '../formato'

  const t = $derived(app.t)
  const n = app.actualizacion
  let abierto = $state(false)
  let dice = $state<HTMLElement>()
  // En una ventana pequeña la respuesta podría quedar debajo del borde.
  $effect(() => { if (n.fallo || n.alDia || n.novedad) dice?.scrollIntoView({ block: 'nearest' }) })
  let caja: HTMLElement
  let boton: HTMLButtonElement
  function tecla(ev: KeyboardEvent): void {
    if (ev.key !== 'Escape' || !abierto) return
    // Escape cierra solo el menú, no la pantalla que hay debajo.
    ev.stopPropagation()
    abierto = false
    boton.focus()
  }
</script>

<svelte:window onpointerdown={(e) => { if (!caja.contains(e.target as Node)) abierto = false }} />

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="ajustes" bind:this={caja} onkeydown={tecla} onfocusout={(e) => { if (e.relatedTarget && !caja.contains(e.relatedTarget as Node)) abierto = false }}>
  <button class="abre" aria-expanded={abierto} aria-controls="ajustes" bind:this={boton} onclick={() => (abierto = !abierto)}>{t.ajustes}
    <svg viewBox="0 0 10 10" width="10" height="10" aria-hidden="true"><path d="M1 3l4 5 4-5" fill="none" stroke="currentColor" stroke-width="1.8" /></svg></button>
  <div id="ajustes" class="panel" role="group" aria-label={t.ajustes} hidden={!abierto}>
    <label><span>{t.tema}</span>
      <select bind:value={app.tema}>
        <option value="auto">{t.temas.auto}</option><option value="claro">{t.temas.claro}</option><option value="oscuro">{t.temas.oscuro}</option>
      </select></label>
    <label><span>{t.idioma}</span>
      <select bind:value={app.idioma}><option value="es">Español</option><option value="en">English</option>{#if app.idioma === 'pseudo'}<option value="pseudo">Pseudo</option>{/if}</select></label>
    {#if app.fuente.ampliar}
      <label><span>{t.texto}</span>
        <select value={String(app.texto)} onchange={(e) => app.ampliar(Number(e.currentTarget.value))}>
          {#each TAMANOS as n (n)}<option value={String(n)}>{n} %</option>{/each}
        </select></label>
      <p>{t.textoTeclas}</p>
    {/if}
    {#if n.version}
      <div class="version">
        <p>{t.nueva.version(n.version.actual)}</p>
        {#if n.version.actualizable}
          <label class="si"><input type="checkbox" checked={n.alAbrir} onchange={(e) => n.elegir(e.currentTarget.checked)} /> <span>{t.nueva.alAbrir}</span></label>
          <p>{t.nueva.red}</p>
          <div class="mira"><button class="enlace" disabled={n.buscando || n.instalando} onclick={() => void n.buscar()}>{n.buscando ? t.nueva.buscando : t.nueva.buscar}</button>
          <p class="dice" role="status" bind:this={dice}>{#if n.fallo}{t.nueva.fallos[n.fallo]}{:else if n.alDia}{t.nueva.alDia}{:else if n.novedad}{t.nueva.hay(mostrable(n.novedad.version))}{/if}</p></div>
        {/if}
      </div>
    {/if}
  </div>
</div>

<style>
  .ajustes { position: relative; }
  .abre { display: flex; align-items: center; gap: 7px; background: none; border: 0; padding: 5px 6px; min-height: 34px; border-radius: 3px; white-space: nowrap; }
  .abre:hover { background: var(--superficie); }
  .panel { position: absolute; right: 0; top: calc(100% + 6px); z-index: 30; width: max-content; max-width: calc(100vw - 32px); max-height: calc(100vh - 70px); overflow-y: auto; display: grid; gap: 8px; padding: 14px 16px; background: var(--superficie); border: 1.5px solid var(--tinta); border-radius: 3px; }
  .panel[hidden] { display: none; }
  label { display: grid; grid-template-columns: minmax(8.5em, auto) minmax(10.5em, auto); align-items: center; gap: 4px 14px; }
  select { background: var(--superficie); border: 0; border-bottom: 1.5px solid var(--linea-fuerte); min-height: 34px; padding: 4px; min-width: 0; font-weight: 600; }
  p { font-size: 13.5px; color: var(--tenue); max-width: 21em; }
  .version { border-top: 1px solid var(--linea); padding-top: 10px; display: grid; gap: 4px; justify-items: start; }
  .si { display: flex; align-items: center; gap: 9px; min-height: 28px; }
  .si input { width: 18px; height: 18px; margin: 0; accent-color: var(--accion); }
  .mira { display: flex; flex-wrap: wrap; align-items: center; gap: 2px 14px; }
  .version .dice { color: var(--tinta); }
  .dice:empty { display: none; }
  @media (max-width: 460px) { label { grid-template-columns: 1fr; } }
</style>
