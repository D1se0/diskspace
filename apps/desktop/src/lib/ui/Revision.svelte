<script lang="ts">
  import { tick } from 'svelte'
  import type { ElementoPlan } from '../contrato/ElementoPlan'
  import { app, VEREDICTOS } from '../estado.svelte'
  import { mostrable, numero, tamano } from '../formato'
  import Mantener from './Mantener.svelte'
  import Muestra from './Muestra.svelte'
  import Rechazo from './Rechazo.svelte'
  import Trabajo from './Trabajo.svelte'

  const t = $derived(app.t)
  const l = $derived(app.t.limpieza)
  const todos = $derived(app.plan?.elementos ?? [])
  // Primero lo que más conviene mirar.
  const grupos = $derived(VEREDICTOS.toReversed().map((v) => ({ v, lista: todos.filter((e) => !e.motivo && e.categoria !== 'duplicados' && e.veredicto === v) })).filter((g) => g.lista.length))
  const copias = $derived(todos.filter((e) => !e.motivo && e.categoria === 'duplicados'))
  const sinPapelera = $derived(todos.filter((e) => e.motivo === 'sin-papelera'))
  const quietos = $derived(todos.filter((e) => e.motivo && e.motivo !== 'sin-papelera'))
  const suma = (v: ElementoPlan[]) => v.reduce((n, e) => n + e.recuperable, 0)
  const van = $derived(app.elegidos('papelera'))
  const siempre = $derived(app.elegidos('definitivo'))
  const maximo = $derived(van.some((e) => e.recuperableEsMaximo))
  const personales = $derived(van.filter((e) => e.veredicto === 'decide-tu' && e.categoria !== 'duplicados').length)
  /** El botón nace debajo: en una ventana baja quedaría fuera de la vista. */
  const alBoton = async () => { await tick(); document.querySelector('.siempre .mantener')?.scrollIntoView({ block: 'center' }) }
  const mios = $derived(todos.filter((e) => (!e.motivo || e.motivo === 'sin-papelera') && e.veredicto === 'decide-tu' && !app.descartados.has(e.id)))
  const hay = $derived(todos.some((e) => !e.motivo || e.motivo === 'sin-papelera'))
  const cifra = (e: ElementoPlan) => (e.recuperableEsMaximo ? t.hasta(tamano(e.recuperable, app.idioma)) : tamano(e.recuperable, app.idioma))
  const n = (x: number) => numero(x, app.idioma)
</script>

{#snippet fila(e: ElementoPlan, fija: boolean)}
  {const fuera = $derived(app.descartados.has(e.id))}
  <li class={{ fuera }}>
    <Muestra textura={e.veredicto} categoria={e.categoria} clave="p{e.id}" ancho={30} alto={40} />
    <div class="que">
      <p class="nombre"><bdi>{mostrable(app.nombre(e.nombre))}</bdi></p>
      <p class="ruta"><bdi>{mostrable(e.ruta)}</bdi></p>
      {#if e.motivo && !e.herramienta}<p>{l.motivos[e.motivo]}{#if e.detalle}{' '}<bdi class="ruta">{mostrable(e.detalle)}</bdi>{/if}</p>
      {:else if !e.motivo}<p class="efecto">{app.nombre(e.siSeBorra)} {app.nombre(e.recuperar)}</p>{/if}
      {#if e.herramienta}<p>{l.oficial} <code>{e.herramienta}</code></p>{/if}
      {#each e.motivo && e.motivo !== 'sin-papelera' ? [] : e.evidencias.filter((x) => x.estado === 'en-contra' && x.tipo in t.desbloqueo.riesgos && x.tipo !== 'abierto') as x (x.tipo)}<p class="ojo">{t.desbloqueo.aceptado} {t.desbloqueo.riesgos[x.tipo]}{#if x.detalle}{' '}<bdi>{mostrable(app.nombre(x.detalle))}</bdi>{/if}</p>{/each}
      {#if e.nube}<p class="ojo">{l.nube}</p>{/if}
    </div>
    <p class="peso voz">{e.enDisco || !e.motivo ? cifra(e) : ''}</p>
    {#if !fija && !app.trabajo}
      <button class="enlace" aria-label="{fuera ? l.incluir : l.dejar}: {mostrable(app.nombre(e.nombre))}" disabled={app.ocupada} onclick={() => app.descartar(e.id, !fuera)}>{fuera ? l.incluir : l.dejar}</button>
    {:else}<span></span>{/if}
  </li>
{/snippet}

<section class="revision" aria-labelledby="revision-titulo">
  <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
  <div class="lista" role="region" aria-labelledby="revision-titulo" tabindex="0">
    <!-- svelte-ignore a11y_autofocus -->
    <h1 id="revision-titulo" class="voz" tabindex="-1" autofocus>{app.trabajo ? l.trabajos[app.trabajo.accion] : hay ? l.titulo : l.ninguno}</h1>
    {#if hay && !app.trabajo}<p class="entrada">{l.entrada}</p>{/if}
    {#if copias.length}
      <section>
        <h2>{t.copias.comprobados}</h2>
        <p class="tenue">{t.copias.comprobadosT}</p>
        <ul>{#each copias as e (e.id)}{@render fila(e, false)}{/each}</ul>
      </section>
    {/if}
    {#each grupos as g (g.v)}
      <section>
        <h2>{t.veredictos[g.v]}</h2>
        <p class="tenue">{t.respuestas[g.v]}</p>
        <ul>{#each g.lista as e (e.id)}{@render fila(e, false)}{/each}</ul>
      </section>
    {/each}
    {#if sinPapelera.length}
      <section>
        <h2>{l.soloDefinitivo}</h2>
        <p class="tenue">{l.soloDefinitivoT}</p>
        <ul>{#each sinPapelera as e (e.id)}{@render fila(e, false)}{/each}</ul>
      </section>
    {/if}
    {#if quietos.length}
      <section>
        <h2>{l.noVan}</h2>
        <p class="tenue">{l.noVanT}</p>
        <ul>{#each quietos as e (e.id)}{@render fila(e, true)}{/each}</ul>
      </section>
    {/if}
  </div>
  <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
  <div class="orden" role="region" aria-label={l.irian} tabindex="0">
    {#if app.trabajo}<Trabajo trabajo={app.trabajo} />
    {:else}
      {#if app.rechazo}<Rechazo />{/if}
      {#if van.length}
        <div>
          <p class="rotulo">{l.irian}</p>
          <p class="cifra voz">{maximo ? t.hasta('') : ''}{tamano(suma(van), app.idioma)}</p>
          <p>{l.cuantos(van.length, n(van.length))}</p>
        </div>
        <p class="ahora">{l.liberas}</p>
        {#if personales}<p>{t.personales(personales, n(personales))}</p>{/if}
        {#if maximo}<p class="tenue">{l.maximo}</p>{/if}
        {#if app.plan?.instantaneas}<p class="tenue">{l.instantaneas}</p>{/if}
        <button class="boton principal" onclick={() => void app.confirmar('papelera')}>{t.papelera}</button>
      {:else if hay && !sinPapelera.length}<p>{l.todoFuera}</p>{/if}
      <button class="boton" onclick={() => app.cerrarPantalla()}>{l.volver}</button>
      {#if hay}
        <details class="siempre" open={sinPapelera.length > 0}>
          <summary>{l.definitivo}</summary>
          <p>{l.definitivoT}</p>
          {#if mios.length}
            <div class="mio">
              <p><strong>{l.tuyo(mios.length, n(mios.length), tamano(suma(mios), app.idioma))}</strong></p>
              <ul class="riesgos">{#each l.riesgos as r, i (r)}{#if i !== 1 || mios.some((e) => e.categoria !== 'duplicados')}<li>{r}</li>{/if}{/each}{#if mios.some((e) => e.nube)}<li>{l.riesgoNube}</li>{/if}</ul>
              <label><input type="checkbox" bind:checked={app.desbloqueado} disabled={app.ocupada} onchange={alBoton} /> <span>{l.desbloquear}</span></label>
            </div>
          {/if}
          {#if siempre.length}<Mantener etiqueta={l.borrar(siempre.length, n(siempre.length), tamano(suma(siempre), app.idioma))} accion={() => void app.confirmar('definitivo')} />{/if}
        </details>
      {/if}
    {/if}
  </div>
</section>

<style>
  .revision { flex: 1; min-width: 0; display: grid; grid-template-columns: minmax(0, 1fr) 340px; min-height: 0; }
  .lista { overflow-y: auto; padding: 24px 28px 40px; }
  .lista:focus-visible, .orden:focus-visible { outline-offset: -3px; }
  h1 { font-size: clamp(26px, 2.8vw, 40px); font-weight: 520; line-height: 1.08; letter-spacing: -0.015em; }
  h1:focus-visible { outline: none; }
  .entrada { font-size: 16.5px; max-width: 44em; margin-top: 8px; }
  .lista section { margin-top: 26px; max-width: 1100px; }
  h2 { font: 650 18px/1.25 var(--datos); }
  .tenue { color: var(--tenue); }
  ul { margin-top: 8px; border-top: 1.5px solid var(--tinta); }
  li { display: grid; grid-template-columns: 30px minmax(0, 1fr) auto 118px; gap: 14px; align-items: start; padding: 11px 0; border-bottom: 1px solid var(--linea); content-visibility: auto; contain-intrinsic-size: auto 92px; }
  .nombre { font-weight: 620; overflow-wrap: anywhere; }
  .ruta { color: var(--tenue); font-size: 13.5px; overflow-wrap: anywhere; user-select: text; }
  .efecto { font-size: 14px; }
  .ojo { font-weight: 600; font-size: 14px; }
  code { font-family: ui-monospace, 'DejaVu Sans Mono', Consolas, monospace; font-size: 13px; user-select: all; }
  .peso { font-size: 17px; font-weight: 700; font-stretch: 88%; white-space: nowrap; text-align: right; }
  li .enlace { text-align: right; padding: 0; }
  li.fuera .nombre, li.fuera .peso { text-decoration: line-through; }
  li.fuera .que, li.fuera .peso { color: var(--tenue); }
  .orden { background: var(--superficie); border-left: 1.5px solid var(--tinta); padding: 24px 22px; display: flex; flex-direction: column; gap: 14px; overflow-y: auto; }
  .orden > :global(*) { flex-shrink: 0; }
  .rotulo { font-weight: 600; }
  .cifra { font-size: 42px; font-weight: 760; font-stretch: 96%; line-height: 1.08; }
  .ahora { font-weight: 600; }
  .siempre { margin-top: 10px; border-top: 1px solid var(--linea); padding-top: 12px; }
  .siempre summary { cursor: pointer; text-decoration: underline; text-underline-offset: 3px; text-decoration-color: var(--linea-fuerte); width: fit-content; }
  .siempre p { margin: 8px 0 10px; }
  .mio { border: 1.5px solid var(--cinabrio); border-radius: 3px; padding: 4px 14px 12px; margin: 12px 0 14px; }
  .riesgos { border: 0; margin: 0 0 12px; padding-left: 1.1em; list-style: disc; }
  .riesgos li { display: list-item; padding: 3px 0; border: 0; content-visibility: visible; font-size: 14.5px; }
  .mio label { display: flex; gap: 10px; align-items: flex-start; font-weight: 600; cursor: pointer; }
  .mio input { flex: none; width: 20px; height: 20px; margin: 1px 0 0; accent-color: var(--accion); }
  @media (max-width: 1120px) {
    .revision { grid-template-columns: minmax(0, 1fr) 292px; }
    .lista { padding: 18px 18px 30px; }
    .orden { padding: 18px 16px; }
    li { grid-template-columns: 30px minmax(0, 1fr) auto; gap: 4px 12px; }
    li .enlace { grid-column: 2 / -1; text-align: left; justify-self: start; }
    .cifra { font-size: 34px; }
  }
  @media (min-width: 2100px) and (min-height: 1100px) {
    .revision { grid-template-columns: minmax(0, 1fr) 460px; }
    .lista section { max-width: 1500px; }
    .lista, .orden { font-size: 18px; padding: 36px 40px; }
    .ruta, .efecto, .ojo { font-size: 16px; }
    .cifra { font-size: 60px; }
  }
  @media (max-width: 760px), (max-height: 460px) {
    .revision { display: flex; flex-direction: column; }
    .lista, .orden { overflow: visible; }
    .orden { border-left: 0; border-top: 1.5px solid var(--tinta); }
  }
</style>
