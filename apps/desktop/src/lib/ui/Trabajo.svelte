<script lang="ts">
  import { app, type Trabajo } from '../estado.svelte'
  import { mostrable, numero } from '../formato'

  let { trabajo }: { trabajo: Trabajo } = $props()
  const t = $derived(app.t.limpieza)
  const a = $derived(trabajo.avance)
</script>

<div class="trabajo" role="group" aria-labelledby="trabajo-titulo">
  <div role="status"><h2 id="trabajo-titulo" class="voz" tabindex="-1" data-llegada>{t.trabajos[trabajo.accion]}</h2></div>
  <progress max={a?.total ?? 1} value={a?.hechos ?? 0} aria-labelledby="trabajo-titulo"></progress>
  <p class="van">{a ? t.van(numero(Math.min(a.hechos + 1, a.total), app.idioma), numero(a.total, app.idioma)) : ' '}</p>
  <p class="nombre"><bdi>{a ? mostrable(app.nombre(a.nombre)) : ' '}</bdi></p>
  <button class="boton" disabled={trabajo.deteniendo} onclick={() => void app.detenerTrabajo()}>{trabajo.deteniendo ? t.deteniendo : t.detener}</button>
  <p class="tenue">{t.siDetienes[trabajo.accion]}</p>
</div>

<style>
  .trabajo { display: flex; flex-direction: column; gap: 10px; }
  h2:focus-visible { outline: none; }
  h2 { font-size: 22px; font-weight: 680; line-height: 1.15; }
  progress { appearance: none; width: 100%; height: 12px; border: 1.5px solid var(--tinta); border-radius: 0; background: transparent; }
  progress::-webkit-progress-bar { background: transparent; }
  progress::-webkit-progress-value { background: var(--tinta); }
  .van { font-weight: 600; }
  .nombre { overflow-wrap: anywhere; min-height: 2.8em; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; overflow: hidden; }
  .tenue { color: var(--tenue); font-size: 13.5px; }
  @media (forced-colors: active) { progress::-webkit-progress-value { background: Highlight; forced-color-adjust: none; } }
</style>
