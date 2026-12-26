<script lang="ts">
  import { app } from '../estado.svelte'
  import { mostrable, tamano } from '../formato'

  const n = $derived(app.actualizacion)
  const t = $derived(app.t.nueva)
  const a = $derived(n.avance)
  const llega = $derived(a !== null && a.total !== null && a.bytes >= a.total)
</script>

{#if n.novedad}
  <div class="aviso">
    <div>
      <div role="status"><p><strong>{t.hay(mostrable(n.novedad.version))}</strong></p>{#if n.fallo}<p>{t.fallos[n.fallo]}</p>{/if}</div>
      {#if n.instalando}<p class="tenue">{#if llega}{t.instalando}{:else}{t.bajando(tamano(a?.bytes ?? 0, app.idioma), a?.total ? tamano(a.total, app.idioma) : null)}{/if}</p>
      {:else}<p class="tenue">{t.tienes(n.version?.actual ?? '')}</p>{/if}
      {#if n.novedad.notas && !n.instalando}<details><summary>{t.cambios}</summary>
        <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
        <div class="notas" role="region" aria-label={t.cambios} tabindex="0">{#each n.novedad.notas.split('\n') as l, i (i)}<p>{mostrable(l)}</p>{/each}</div></details>{/if}
    </div>
    {#if !n.instalando}
      <button class="boton" disabled={app.ocupada} onclick={() => void n.instalar()}>{t.instalar}</button>
      <button class="enlace" onclick={() => (n.novedad = null)}>{t.luego}</button>
    {/if}
  </div>
{/if}

<style>
  .aviso { display: flex; flex-wrap: wrap; align-items: center; gap: 8px 20px; padding: 10px 20px; background: var(--superficie); border-bottom: 1.5px solid var(--tinta); }
  .aviso > div { flex: 1 1 420px; min-width: 0; overflow-wrap: anywhere; }
  .tenue { color: var(--tenue); }
  details { margin-top: 2px; }
  summary { cursor: pointer; width: fit-content; min-height: 24px; text-decoration: underline; text-underline-offset: 3px; text-decoration-color: var(--linea-fuerte); }
  .notas { max-width: 48em; max-height: min(26vh, 14em); overflow: auto; margin-top: 4px; padding: 2px 0 2px 14px; border-left: 1.5px solid var(--linea-fuerte); }
  @media (max-width: 760px) { .aviso > div { flex-basis: 260px; } }
</style>
