<script lang="ts">
  import { app } from '../estado.svelte'
  import { mostrable, numero, tamano } from '../formato'
  import Mantener from './Mantener.svelte'
  import Trabajo from './Trabajo.svelte'

  const t = $derived(app.t)
  const l = $derived(app.t.limpieza)
  const d = $derived(app.desenlace!)
  const tratados = $derived(d.operaciones.flatMap((o) => o.elementos).filter((e) => d.ids.has(e.id)))
  const n = (x: number) => numero(x, app.idioma)
  const suma = (estado: string) => tratados.reduce((s, e) => s + (e.estado === estado ? e.recuperable : 0), 0)
  const enPapelera = $derived(tratados.filter((e) => e.restaurable))
  const restaurados = $derived(tratados.filter((e) => e.estado === 'restaurado').length)
  const borrado = $derived(suma('borrado'))
  /** Lo que no salió como se pidió. */
  const bien = $derived({ papelera: 'en-papelera', definitivo: 'borrado', restaurar: 'restaurado', vaciar: 'borrado' }[d.accion])
  const mal = $derived(tratados.filter((e) => e.estado !== bien || e.motivo))
  const ocupados = $derived(mal.filter((e) => e.motivo === 'destino-ocupado' && e.restaurable).map((e) => e.id))
  const medido = $derived(d.operaciones.length === 1 ? d.operaciones[0]!.medido : null)
  let vaciando = $state(false)
</script>

<div class="desenlace">
  {#if app.trabajo}<Trabajo trabajo={app.trabajo} />
  {:else}
    <div class="linea">
      <div role="status">
        {#if d.accion === 'papelera'}
          {#if enPapelera.length}<h2 tabindex="-1" data-llegada aria-describedby="desenlace-mas">{t.movido(tamano(suma('en-papelera'), app.idioma))}</h2><p id="desenlace-mas">{t.liberado}</p>
          {:else}<h2 tabindex="-1" data-llegada>{l.nada}</h2>{/if}
        {:else if d.accion === 'restaurar'}
          <h2 tabindex="-1" data-llegada>{restaurados ? l.restaurados(restaurados, n(restaurados)) : l.nadaRestaurado}</h2>
        {:else}
          {#if borrado > 0}<h2 tabindex="-1" data-llegada aria-describedby="desenlace-mas">{l.borrado(tamano(borrado, app.idioma))}</h2><p id="desenlace-mas">{medido === null ? '' : medido > 0 ? l.medido(tamano(medido, app.idioma)) : l.sinMedir}</p>
          {:else}<h2 tabindex="-1" data-llegada>{l.nada}</h2>{/if}
        {/if}
        {#if d.operaciones.some((o) => o.cancelada) && d.accion !== 'restaurar'}<p>{l.detenida}</p>{/if}
      </div>
      <div class="botones">
        {#if d.accion === 'papelera' && enPapelera.length}<button class="boton" disabled={app.ocupada} onclick={() => void app.restaurar(enPapelera.map((e) => e.id))}>{t.deshacer}</button>{/if}
        {#if ocupados.length}<button class="boton" disabled={app.ocupada} onclick={() => void app.restaurar(ocupados, true)}>{l.otroNombre}</button>{/if}
        {#if d.accion === 'papelera' && enPapelera.length && !vaciando}<button class="enlace" onclick={() => (vaciando = true)}>{l.vaciar}</button>{/if}
        <button class="enlace" onclick={() => (app.desenlace = null)}>{t.cerrar}</button>
      </div>
    </div>
    {#if vaciando && enPapelera.length}
      <div class="vaciar">
        <p>{l.vaciarT}</p>
        <Mantener etiqueta={l.vaciarMio(enPapelera.length, n(enPapelera.length), tamano(suma('en-papelera'), app.idioma))} desactivado={app.ocupada} accion={() => void app.vaciar(enPapelera.map((e) => e.id))} />
      </div>
    {/if}
    {#if mal.length}
      <details open={mal.length <= 3}>
        <summary>{d.accion === 'restaurar' || d.accion === 'vaciar' ? l.quedan(mal.length, n(mal.length)) : l.pendientes(mal.length, n(mal.length))}</summary>
        <ul>
          {#each mal.slice(0, 50) as e (e.id)}
            <li><strong><bdi>{mostrable(app.nombre(e.nombre))}</bdi></strong>. {e.estado === 'omitido' || e.estado === 'en-papelera' ? '' : `${l.estados[e.estado]}. `}{e.motivo ? l.motivos[e.motivo] : ''} {#if e.detalle}<bdi class="tenue">{mostrable(e.detalle)}</bdi>{/if}</li>
          {/each}
          {#if mal.length > 50}<li>{t.lectura.y}</li>{/if}
        </ul>
      </details>
    {/if}
  {/if}
</div>

<style>
  .desenlace { margin-top: 16px; padding: 12px 16px; max-width: min(620px, 100%); background: var(--superficie); border: 1.5px solid var(--tinta); border-radius: 3px; }
  h2 { font: 700 1em/1.4 var(--datos); }
  h2:focus-visible { outline: none; }
  .linea { display: flex; flex-wrap: wrap; align-items: center; gap: 10px 24px; }
  .botones { display: flex; flex-wrap: wrap; align-items: center; gap: 4px 16px; }
  .vaciar { margin-top: 12px; padding-top: 12px; border-top: 1px solid var(--linea); display: flex; flex-direction: column; gap: 8px; }
  details { margin-top: 10px; }
  summary { cursor: pointer; font-weight: 600; width: fit-content; }
  ul { max-height: 190px; overflow-y: auto; margin-top: 4px; }
  li { padding: 3px 0; overflow-wrap: anywhere; font-size: 14px; }
  .tenue { color: var(--tenue); }
  @media (min-width: 2100px) and (min-height: 1100px) { .desenlace { max-width: 900px; font-size: 20px; padding: 18px 24px; } li { font-size: 18px; } }
</style>
