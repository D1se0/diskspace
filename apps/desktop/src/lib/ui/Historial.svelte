<script lang="ts">
  import type { Operacion } from '../contrato/Operacion'
  import { app } from '../estado.svelte'
  import { hora, mostrable, numero, tamano } from '../formato'
  import Desenlace from './Desenlace.svelte'
  import Mantener from './Mantener.svelte'
  import Muestra from './Muestra.svelte'
  import Rechazo from './Rechazo.svelte'

  const t = $derived(app.t)
  const l = $derived(app.t.limpieza)
  const INDICE = { 'a-favor': 0, 'en-contra': 1, 'no-comprobable': 2 } as const
  const n = (x: number) => numero(x, app.idioma)
  const vuelven = (o: Operacion) => o.elementos.filter((e) => e.restaurable)
  const vueltos = (o: Operacion) => o.elementos.filter((e) => e.estado === 'restaurado').length
  let guardado = $state('')
  let vaciando = $state<number | null>(null)

  async function exportar(csv: boolean): Promise<void> {
    try {
      guardado = l.exportado(await app.fuente.exportar(csv))
    } catch (e) {
      guardado = ''
      app.rechazo = typeof e === 'object' && e !== null && 'motivo' in e ? (e as NonNullable<typeof app.rechazo>) : { motivo: 'otro', detalle: String(e) }
    }
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
<section class="historial" aria-labelledby="historial-titulo" tabindex="0">
  <header>
    <div>
      <!-- svelte-ignore a11y_autofocus -->
      <h1 id="historial-titulo" class="voz" tabindex="-1" autofocus>{l.historial}</h1>
      <p class="entrada">{l.historialT}</p>
    </div>
    <div class="botones">
      {#if app.historial?.length}<span>{l.exportar}:</span><button class="enlace" onclick={() => void exportar(false)}>JSON</button><button class="enlace" onclick={() => void exportar(true)}>CSV</button>{/if}
      <button class="boton" disabled={app.ocupada} onclick={() => app.cerrarPantalla()}>{t.volver}</button>
    </div>
  </header>
  <p role="status" class="guardado"><bdi>{mostrable(guardado)}</bdi></p>
  {#if app.rechazo}<Rechazo />{/if}
  {#if app.desenlace || app.trabajo}<Desenlace />{/if}
  {#if app.historial && !app.historial.length && !app.rechazo}<p class="entrada">{l.historialVacio}</p>{/if}
  {#if app.historial?.length}<ol>
    {#each app.historial as o, i (o.id)}
      {const dentro = $derived(vuelven(o))}
      <li class="operacion">
        <details open={i === 0}>
          <summary>
            <span class="cuando">{hora(o.fecha, app.idioma)}</span>
            <span class="modo">{l.operacion[o.modo]}</span>
            <span>{l.cuantos(o.elementos.length, n(o.elementos.length))}</span>
            <span class="voz">{[o.enPapelera ? l.enPapelera(tamano(o.enPapelera, app.idioma)) : '', o.borrado ? l.borrado(tamano(o.borrado, app.idioma)) : '', vueltos(o) ? l.restaurados(vueltos(o), n(vueltos(o))) : ''].filter(Boolean).join(' · ')}</span>
            {#if o.interrumpida}<span>{l.interrumpida}</span>{:else if o.cancelada}<span>{l.detenidaCorto}</span>{/if}
          </summary>
          <ul>
            {#each o.elementos as e (e.id)}
              <li class="elemento">
                <Muestra textura={e.veredicto} categoria={e.categoria} clave="h{e.id}" ancho={26} alto={34} />
                <div>
                  <p class="nombre"><bdi>{mostrable(app.nombre(e.nombre))}</bdi></p>
                  <p class="tenue"><bdi>{mostrable(e.ruta)}</bdi></p>
                  <p><strong>{l.estados[e.estado]}.</strong> {e.motivo ? l.motivos[e.motivo] : ''} {#if e.detalle}<bdi class="tenue">{mostrable(e.detalle)}</bdi>{/if}</p>
                  <details class="pruebas">
                    <summary>{l.evidencias}</summary>
                    <p>{t.veredicto}: {t.veredictos[e.veredicto]}</p>
                    <ul>{#each e.evidencias as x (x.tipo)}<li>{t.evidencias[x.tipo][INDICE[x.estado]]} <span class="tenue">({t.estados[x.estado]})</span></li>{/each}</ul>
                  </details>
                </div>
                <p class="peso voz">{tamano(e.enDisco, app.idioma)}</p>
                {#if e.restaurable}<button class="enlace" disabled={app.ocupada} aria-label="{e.motivo === 'destino-ocupado' ? l.otroNombre : l.restaurar}: {mostrable(app.nombre(e.nombre))}" onclick={() => void app.restaurar([e.id], e.motivo === 'destino-ocupado')}>{e.motivo === 'destino-ocupado' ? l.otroNombre : l.restaurar}</button>{:else}<span></span>{/if}
              </li>
            {/each}
          </ul>
          {#if dentro.length}
            <div class="acciones">
              {#if dentro.length > 1}<button class="boton" disabled={app.ocupada} onclick={() => void app.restaurar(dentro.map((e) => e.id))}>{l.restaurarTodo}</button>{/if}
              {#if vaciando === o.id}
                <div class="vaciar"><p>{l.vaciarT}</p><Mantener etiqueta={l.vaciarMio(dentro.length, n(dentro.length), tamano(o.enPapelera, app.idioma))} desactivado={app.ocupada} accion={() => void app.vaciar(dentro.map((e) => e.id))} /></div>
              {:else}<button class="enlace" disabled={app.ocupada} onclick={() => (vaciando = o.id)}>{l.vaciar}</button>{/if}
            </div>
          {/if}
        </details>
      </li>
    {/each}
  </ol>{/if}
</section>

<style>
  .historial { flex: 1; min-width: 0; overflow-y: auto; padding: 24px 28px 40px; }
  .historial:focus-visible { outline-offset: -3px; }
  header { display: flex; flex-wrap: wrap; justify-content: space-between; align-items: flex-start; gap: 12px 24px; max-width: 1200px; }
  h1 { font-size: clamp(26px, 2.8vw, 40px); font-weight: 520; line-height: 1.08; letter-spacing: -0.015em; }
  h1:focus-visible { outline: none; }
  .entrada { font-size: 16.5px; margin-top: 8px; }
  .botones { display: flex; align-items: center; flex-wrap: wrap; gap: 4px 14px; }
  .guardado { min-height: 1.4em; margin-top: 6px; font-weight: 600; overflow-wrap: anywhere; user-select: text; }
  ol { margin-top: 12px; border-top: 1.5px solid var(--tinta); max-width: 1200px; }
  .operacion { border-bottom: 1.5px solid var(--linea-fuerte); }
  .operacion > details > summary { display: flex; flex-wrap: wrap; align-items: baseline; gap: 2px 18px; padding: 13px 4px; cursor: pointer; }
  .operacion > details > summary:hover { background: var(--superficie); }
  .cuando { font-weight: 650; min-width: 9.5em; }
  .modo { font-weight: 600; }
  .elemento { display: grid; grid-template-columns: 26px minmax(0, 1fr) auto 128px; gap: 13px; align-items: start; padding: 10px 4px; border-top: 1px solid var(--linea); content-visibility: auto; contain-intrinsic-size: auto 104px; }
  .nombre { font-weight: 620; overflow-wrap: anywhere; }
  .tenue { color: var(--tenue); font-size: 13.5px; overflow-wrap: anywhere; }
  .peso { font-weight: 700; font-stretch: 88%; font-size: 16px; white-space: nowrap; }
  .elemento > .enlace { text-align: right; padding: 0; }
  .pruebas summary { cursor: pointer; width: fit-content; font-size: 14px; text-decoration: underline; text-underline-offset: 3px; text-decoration-color: var(--linea-fuerte); }
  .pruebas { font-size: 14px; }
  .acciones { display: flex; flex-wrap: wrap; align-items: flex-start; gap: 8px 18px; padding: 10px 4px 16px; }
  .vaciar { flex: 1 1 320px; max-width: 480px; display: flex; flex-direction: column; gap: 8px; }
  @media (max-width: 1120px) {
    .historial { padding: 18px 18px 30px; }
    .elemento { grid-template-columns: 26px minmax(0, 1fr) auto; gap: 4px 12px; }
    .elemento > .enlace { grid-column: 2 / -1; text-align: left; justify-self: start; }
  }
  @media (min-width: 2100px) and (min-height: 1100px) { .historial { font-size: 18px; padding: 36px 40px; } header, ol { max-width: 1600px; } .tenue, .pruebas, .pruebas summary { font-size: 16px; } }
  @media (max-width: 760px), (max-height: 460px) { .historial { overflow: visible; } }
</style>
