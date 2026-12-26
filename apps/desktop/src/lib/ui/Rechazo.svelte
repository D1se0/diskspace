<script lang="ts">
  import { app } from '../estado.svelte'
  import { mostrable } from '../formato'

  const t = $derived(app.t.limpieza)
  const r = $derived(app.rechazo!)
</script>

<div class="rechazo" role="alert">
  <p><strong>{t.fallo}.</strong> {r.motivo === 'otro' ? '' : t.motivos[r.motivo]}</p>
  <p>{t.remedios[r.motivo] ?? t.falloQue}</p>
  {#if r.detalle}<p class="tenue">{t.tecnico}: <bdi>{mostrable(r.detalle)}</bdi></p>{/if}
</div>

<style>
  .rechazo { border: 1.5px solid var(--cinabrio); border-radius: 3px; background: var(--superficie); padding: 11px 14px; }
  .rechazo p + p { margin-top: 5px; }
  .tenue { color: var(--tenue); font-size: 13.5px; overflow-wrap: anywhere; }
</style>
