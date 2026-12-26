<script lang="ts">
  import type { FormatoInforme } from '../contrato/FormatoInforme'
  import { app, rechazoDe } from '../estado.svelte'
  import { mostrable } from '../formato'
  import Hoja from './Hoja.svelte'

  const l = $derived(app.t.informe)
  const FORMATOS: FormatoInforme[] = ['html', 'csv', 'json']
  let formato = $state<FormatoInforme>('html')
  let ocultar = $state(true)
  let guardando = $state(false)
  let donde = $state('')
  async function guardar(): Promise<void> {
    guardando = true
    app.rechazo = null
    donde = ''
    try {
      donde = await app.fuente.informe(formato, ocultar, app.idioma === 'en')
    } catch (e) {
      app.rechazo = rechazoDe(e)
    } finally {
      guardando = false
    }
  }
</script>

<Hoja titulo={l.titulo} entrada={l.entrada}>
  <form onsubmit={(e) => { e.preventDefault(); void guardar() }}>
    <fieldset>
      <legend>{l.formato}</legend>
      {#each FORMATOS as f (f)}<label><input type="radio" name="formato" value={f} bind:group={formato} /> {l.formatos[f]}</label>{/each}
    </fieldset>
    <div>
      <label class="fuerte"><input type="checkbox" bind:checked={ocultar} aria-describedby="ocultar-que" /> {l.ocultar}</label>
      <p id="ocultar-que">{ocultar ? l.ocultarT : l.completo}</p>
    </div>
    <button class="boton principal" disabled={guardando}>{l.guardar}</button>
  </form>
  <p role="status" class="donde">{#if donde}<bdi>{mostrable(app.t.limpieza.exportado(donde))}</bdi>{/if}</p>
</Hoja>

<style>
  form { display: grid; gap: 22px; justify-items: start; margin-top: 24px; max-width: 46em; }
  fieldset { border: 0; margin: 0; padding: 0; }
  legend { padding: 0; font-weight: 650; margin-bottom: 4px; }
  label { display: flex; align-items: center; gap: 10px; min-height: 34px; }
  .fuerte { font-weight: 650; }
  #ocultar-que { padding-left: 28px; min-height: 2.8em; }
  .donde { margin-top: 18px; font-weight: 600; overflow-wrap: anywhere; user-select: text; }
</style>
