<script lang="ts">
  import { app, VEREDICTOS } from '../estado.svelte'
  import { tamano } from '../formato'
  import { MINERALES, mineralDe, type Mineral } from '../mapa/minerales'
  import Muestra from './Muestra.svelte'

  const t = $derived(app.t)
  let dialogo: HTMLDialogElement
  $effect(() => {
    if (app.leyenda && !dialogo.open) dialogo.showModal()
  })
  function cerrar(): void {
    localStorage.setItem('leyenda-vista', '1')
    app.leyenda = false
  }
  /** La capa mayor de cada veredicto, tomada de este disco. */
  const ejemplos = $derived(new Map(VEREDICTOS.map((v) => [v, app.zonas.flatMap((z) => z.contenido.mayores).filter((c) => c.veredicto === v).sort((a, b) => b.enDisco - a.enDisco)[0]])))
</script>

<dialog bind:this={dialogo} onclose={cerrar} aria-labelledby="ley-titulo">
  <!-- svelte-ignore a11y_autofocus -->
  <h2 id="ley-titulo" class="voz" tabindex="-1" autofocus>{t.ley.titulo}</h2>
  <p class="entrada">{t.ley.entrada}</p>
  <div class="dos">
    <section>
      <h3>{t.ley.textura}</h3>
      <ul>
        {#each VEREDICTOS as v (v)}
          {const e = $derived(ejemplos.get(v))}
          <li>
            <Muestra textura={v} mineral={e ? mineralDe(e.categoria) : 'turquesa'} clave={e ? `c${e.id}` : v} ancho={44} alto={50} />
            <span><strong>{t.veredictos[v]}</strong>{#if e}<span class="tenue">{app.nombre(e.nombre)}, {tamano(e.enDisco, app.idioma)}</span>{/if}</span>
          </li>
        {/each}
        <li><Muestra textura="sedimento" mineral="basalto" clave="sedimento" ancho={44} alto={50} /><span><strong>{t.sedimento}</strong><span class="tenue">{t.ley.sedimento}</span></span></li>
        <li><Muestra textura="decide-tu" mineral="turquesa" clave="grieta" ancho={44} alto={50} grieta /><span><strong>{t.ley.grieta}</strong><span class="tenue">{t.ley.grietaT}</span></span></li>
      </ul>
    </section>
    <section>
      <h3>{t.ley.profundidad}</h3><p>{t.ley.profundidadT}</p>
      <h3>{t.ley.grosor}</h3><p>{t.ley.grosorT}</p>
      <h3>{t.ley.color}</h3>
      <ul class="colores">
        {#each Object.keys(MINERALES) as m (m)}<li><span class="tinta" style:background={MINERALES[m as Mineral]}></span>{t.familias[m as Mineral]}</li>{/each}
      </ul>
    </section>
  </div>
  <p class="tenue teclado">{t.ley.teclado}</p>
  <div class="cierre"><button class="boton principal" onclick={() => dialogo.close()}>{t.ley.empezar}</button></div>
</dialog>

<style>
  dialog { width: min(780px, calc(100vw - 40px)); max-height: calc(100vh - 32px); overflow-y: auto; background: var(--superficie); color: var(--tinta); border: 1.5px solid var(--tinta); border-radius: 3px; padding: 26px 30px 0; }
  /* El botón queda a la vista aunque la leyenda no quepa entera. */
  .cierre { position: sticky; bottom: 0; margin: 0 -30px; padding: 12px 30px 22px; border-top: 1px solid var(--linea); background: var(--superficie); }
  dialog::backdrop { background: rgb(8 16 18 / 0.55); }
  h2:focus-visible { outline: none; }
  h2 { font-size: 27px; font-weight: 700; font-stretch: 100%; line-height: 1.15; }
  h3 { font-size: 15px; font-weight: 650; margin: 0 0 3px; }
  .entrada { margin: 4px 0 18px; font-size: 16px; }
  .dos { display: grid; grid-template-columns: 1fr 1.1fr; gap: 30px; }
  section > p { margin-bottom: 13px; }
  li { display: flex; align-items: center; gap: 13px; padding: 4px 0; }
  li strong { display: block; font-weight: 600; }
  .tenue { color: var(--tenue); font-size: 13.5px; }
  .colores { margin-bottom: 12px; }
  .colores li { padding: 2px 0; gap: 10px; }
  .tinta { width: 26px; height: 14px; border: 1px solid var(--linea-fuerte); flex: none; forced-color-adjust: none; }
  .teclado { margin: 8px 0 4px; }
  @media (max-width: 640px) { dialog { padding: 18px 18px 0; } .cierre { margin: 0 -18px; padding: 10px 18px 14px; } .dos { grid-template-columns: 1fr; gap: 14px; } }
</style>
