<script lang="ts">
  import type { Ficha } from '../contrato/Ficha'
  import { app, seleccionable } from '../estado.svelte'
  import { edad, fecha, mostrable, numero, tamano } from '../formato'
  import Desbloqueo from './Desbloqueo.svelte'
  import Muestra from './Muestra.svelte'
  import { entrar } from './foco'
  import Rechazo from './Rechazo.svelte'

  const c = $derived(app.fichaDe!)
  const t = $derived(app.t)
  let ficha = $state.raw<Ficha | null>(null)
  let sinAbrir = $state.raw<{ motivo: string; detalle: string | null } | null>(null)
  $effect(() => {
    const id = c.id
    void c.veredicto
    ficha = null
    sinAbrir = null
    void app.fuente.ficha(id).then((f) => {
      if (app.fichaDe?.id === id) ficha = f
    })
  })
  /** Al abrir la ficha se comprueban más cosas: el veredicto solo puede empeorar. */
  const veredicto = $derived(ficha?.veredicto ?? c.veredicto)
  const libre = $derived(seleccionable({ ...c, veredicto }) && !ficha?.herramienta)
  const dentro = $derived(app.enBandeja(c) !== null)
  const gana = $derived(tamano(c.recuperable, app.idioma))
  const INDICE = { 'a-favor': 0, 'en-contra': 1, 'no-comprobable': 2 } as const
</script>

<section class="ficha" aria-labelledby="ficha-nombre">
  <header>
    <Muestra textura={veredicto} categoria={c.categoria} clave="c{c.id}" ancho={52} alto={84} grieta={c.sinComprobar} />
    <div class="quien">
      <h2 id="ficha-nombre" tabindex="-1" aria-describedby="ficha-respuesta" {@attach entrar}><bdi>{mostrable(app.nombre(c.nombre))}</bdi></h2>
      <p class="cifra voz">{tamano(c.enDisco, app.idioma)}</p>
      <p class="veredicto">{t.veredictos[veredicto]}</p>
    </div>
    <button class="cerrar" aria-label={t.cerrar} onclick={() => (app.fichaDe = null)}>
      <svg viewBox="0 0 16 16" width="16" height="16" aria-hidden="true"><path d="M3 3l10 10M13 3L3 13" stroke="currentColor" stroke-width="1.8" /></svg>
    </button>
  </header>
  <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
  <div class="cuerpo" role="region" aria-labelledby="ficha-nombre" tabindex="0">
    <p class="respuesta" id="ficha-respuesta">{t.respuestas[veredicto]}</p>
    {#if ficha}
      <dl>
        <dt>{t.queEs}</dt><dd>{app.nombre(ficha.queEs)}</dd>
        <dt>{t.siBorro}</dt><dd>{app.nombre(ficha.siSeBorra)}</dd>
        <dt>{t.recupero}</dt><dd>{app.nombre(ficha.recuperar)}</dd>
        <dt>{t.gano}</dt><dd>{!libre && veredicto === 'en-uso' && !ficha.herramienta ? t.ganoSiQuitas(gana) : !libre ? t.ganoNada : c.recuperableEsMaximo ? t.ganoMaximo(gana) : t.ganoTexto(gana)}</dd>
        <dt>{t.deQuien}</dt><dd>{app.nombre(ficha.propietario)}</dd>
      </dl>
      <h3>{t.comprobado}</h3>
      <ul class="evidencias">
        {#each ficha.evidencias as e (e.tipo)}
          <li>
            <svg viewBox="0 0 16 16" width="16" height="16" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.8">
              {#if e.estado === 'a-favor'}<path d="M2.5 8.5l3.5 3.5 7.5-8" />{:else if e.estado === 'en-contra'}<path d="M8 2v8M8 12.4v2" />{:else}<path d="M9 1L6 6l4 3-3 6" />{/if}
            </svg>
            <span>{t.evidencias[e.tipo][INDICE[e.estado]]} <span class="tenue">({t.estados[e.estado]})</span>{#if e.detalle}<span class="pormenor"><bdi>{mostrable(app.nombre(e.detalle))}</bdi></span>{/if}</span>
          </li>
        {/each}
      </ul>
      <table>
        <tbody>
          <tr><th scope="row">{t.categoria}</th><td>{t.categorias[c.categoria]}</td></tr>
          <tr><th scope="row">{t.contiene}</th><td>{t.elementos(c.elementos, numero(c.elementos, app.idioma))}</td></tr>
          <tr><th scope="row">{t.logico}</th><td>{tamano(c.logico, app.idioma)}</td></tr>
          <tr><th scope="row">{t.origenes[c.origenFecha]}</th><td>{fecha(c.fecha, app.idioma)}, {edad(c.fecha, app.ahora, app.idioma)}</td></tr>
          <tr><th scope="row">{t.ubicacion}</th><td class="ruta"><bdi>{mostrable(ficha.ruta)}</bdi>{#if c.padre !== null}<button class="enlace abrir" onclick={async () => (sinAbrir = await app.abrirUbicacion(c))}>{t.abrirUbicacion}</button>{/if}{#if sinAbrir}<span role="alert">{sinAbrir.motivo === 'desaparecido' ? t.limpieza.motivos.desaparecido : t.noAbre} {#if sinAbrir.detalle}<bdi class="tenue">{mostrable(sinAbrir.detalle)}</bdi>{/if}</span>{/if}</td></tr>
          {#if ficha.herramienta}<tr><th scope="row">{t.herramienta}</th><td class="ruta"><code>{ficha.herramienta}</code></td></tr>{/if}
          {#if ficha.fuente}<tr><th scope="row">{t.fuente}</th><td class="ruta">{ficha.fuente}</td></tr>{/if}
        </tbody>
      </table>
    {/if}
  </div>
  <footer>
    {#if app.rechazo}<Rechazo />{/if}
    {#if ficha?.herramienta && veredicto !== 'protegido'}<p>{t.limpieza.oficial} <code>{ficha.herramienta}</code></p>
    {:else if veredicto === 'en-uso'}{#if ficha}{#key c.id}<Desbloqueo capa={c} {ficha} />{/key}{/if}
    {:else if veredicto === 'protegido'}<p class="tenue">{t.bloqueado.protegido}</p>
    {:else if libre}
      <!-- La ficha tapa la bandeja: el siguiente paso tiene que estar aquí. -->
      {#if dentro && app.puedeRetirar}<button class="boton principal" disabled={app.ocupada || app.asentando} onclick={() => void app.revisar()}>{app.preparando ? t.limpieza.preparando : t.limpieza.revisarBandeja}</button>{/if}
      <button class={['boton', { principal: !dentro }]} onclick={() => app.alternar(c)}>{dentro ? t.quitar : t.seleccionar}</button>
    {/if}
    {#if c.hijos}<button class="boton" onclick={() => void app.abrirDesde(c)}>{t.abrir}</button>{/if}
    {#if c.ignorada}<p class="tenue">{t.ignorada}</p>
    {:else if ficha && c.padre !== null && veredicto !== 'protegido' && veredicto !== 'en-uso'}<button class="enlace" disabled={app.ocupada || !app.puedeRetirar} onclick={() => void app.ignorar(c)}>{t.ignorar}</button>{/if}
  </footer>
</section>

<style>
  .ficha { display: flex; flex-direction: column; min-height: 0; flex: 1; }
  header { display: flex; gap: 14px; padding: 18px 16px 14px 18px; border-bottom: 1.5px solid var(--tinta); }
  .quien { flex: 1; min-width: 0; }
  h2 { font: 640 17px/1.25 var(--datos); overflow-wrap: anywhere; max-height: 5.2em; padding-bottom: 4px; overflow-y: auto; }
  h2:focus-visible { outline: none; }
  .cifra { font-size: 27px; font-weight: 720; font-stretch: 86%; line-height: 1.25; }
  .veredicto { font-weight: 600; font-size: 14px; }
  .cerrar { align-self: flex-start; width: 32px; height: 32px; display: grid; place-items: center; background: none; border: 0; }
  .cuerpo { flex: 1; overflow-y: auto; padding: 14px 18px 18px; min-height: 0; }
  .cuerpo:focus-visible { outline-offset: -3px; }
  .respuesta { font-size: 17px; line-height: 1.35; font-weight: 550; margin-bottom: 14px; }
  dt, h3 { font-size: 13px; color: var(--tenue); font-weight: 600; }
  dd { margin: 1px 0 11px; }
  h3 { margin: 4px 0 6px; }
  .evidencias li { display: flex; gap: 9px; padding: 3px 0; }
  .evidencias svg { flex: none; margin-top: 2px; }
  .pormenor { display: block; font-size: 13.5px; line-height: 1.35; color: var(--tenue); overflow-wrap: anywhere; }
  code { font-family: ui-monospace, 'DejaVu Sans Mono', Consolas, monospace; font-size: 13px; user-select: all; }
  .ruta { user-select: text; }
  .tenue { color: var(--tenue); }
  table { width: 100%; border-collapse: collapse; margin-top: 14px; font-size: 13.5px; }
  th, td { text-align: left; vertical-align: top; padding: 5px 0; border-top: 1px solid var(--linea); }
  th { font-weight: 400; color: var(--tenue); padding-right: 12px; width: 40%; }
  .ruta { overflow-wrap: anywhere; }
  .abrir { display: block; user-select: none; padding: 4px 0; }
  footer { display: flex; flex-wrap: wrap; gap: 8px; padding: 12px 18px; border-top: 1px solid var(--linea); }
  footer .boton { flex: 1 1 auto; }
  @media (max-width: 760px), (max-height: 460px) { .ficha { flex: 1 0 auto; } .cuerpo { overflow: visible; } header { position: sticky; top: 0; z-index: 1; background: var(--superficie); padding: 10px 16px; } }
</style>
