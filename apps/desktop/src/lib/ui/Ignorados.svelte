<script lang="ts">
  import type { Ignorado } from '../contrato/Ignorado'
  import { app, rechazoDe } from '../estado.svelte'
  import { fecha, mostrable } from '../formato'
  import Hoja from './Hoja.svelte'

  const l = $derived(app.t.ignorados)
  let v = $state.raw<Ignorado[] | null>(null)
  $effect(() => {
    void app.version
    app.fuente.ignorados().then((x) => (v = x), (e) => (app.rechazo = rechazoDe(e)))
  })
</script>

<Hoja titulo={l.titulo} entrada={l.entrada}>
  {#if v && !v.length}<h2 class="nada">{l.nada}</h2><p>{l.nadaT}</p>
  {:else if v}<ul class="filas">
    {#each v as x (x.id)}
      <li>
        <div><p class="nombre"><bdi>{mostrable(x.ruta)}</bdi></p><p class="tenue">{l.desde(fecha(x.fecha, app.idioma))}</p></div>
        <button class="boton" aria-label="{l.quitar}: {mostrable(x.ruta)}" onclick={() => void app.noIgnorar(x.id)}>{l.quitar}</button>
      </li>
    {/each}
  </ul>{/if}
</Hoja>

<style>
  li { display: flex; align-items: center; justify-content: space-between; gap: 18px; padding: 12px 0; }
  li > div { min-width: 0; }
  li .boton { flex: none; }
</style>
