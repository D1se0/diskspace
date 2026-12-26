<script lang="ts">
  import { app } from '../estado.svelte'
  import { mostrable, numero, tamano } from '../formato'
  import Muestra from './Muestra.svelte'
  import Rechazo from './Rechazo.svelte'

  const t = $derived(app.t)
  const ORDEN = { protegido: 0, 'en-uso': 1, 'decide-tu': 2, regenerable: 3, listo: 4 }
  // Primero lo que más conviene mirar.
  const muestras = $derived([...app.seleccion.values()].sort((a, b) => ORDEN[a.veredicto] - ORDEN[b.veredicto] || b.enDisco - a.enDisco))
  const personales = $derived(muestras.filter((m) => m.veredicto === 'decide-tu').length)
</script>

<section class="bandeja" aria-labelledby="bandeja-titulo">
  <header>
    <h2 id="bandeja-titulo">{t.bandeja}</h2>
    <button class="enlace" onclick={() => (app.seleccion = new Map())}>{t.vaciarBandeja}</button>
    <button class="fuera" aria-label={t.cerrar} onclick={() => (app.bandejaAbierta = false)}>
      <svg viewBox="0 0 16 16" width="16" height="16" aria-hidden="true"><path d="M3 3l10 10M13 3L3 13" stroke="currentColor" stroke-width="1.8" /></svg>
    </button>
  </header>
  <ul>
    {#each muestras as m (m.id)}
      <li>
        <Muestra textura={m.veredicto} categoria={m.categoria} clave="c{m.id}" ancho={36} alto={48} grieta={m.sinComprobar} />
        <button class="datos" onclick={() => (app.fichaDe = m)}>
          <span class="nombre"><bdi>{mostrable(app.nombre(m.nombre))}</bdi></span>
          <span class="tenue">{m.recuperableEsMaximo ? t.hasta(tamano(m.recuperable, app.idioma)) : tamano(m.recuperable, app.idioma)} · {t.veredictos[m.veredicto]}</span>
        </button>
        <button class="fuera" aria-label="{t.quitar}: {mostrable(app.nombre(m.nombre))}" onclick={() => app.alternar(m)}>
          <svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true"><path d="M3 3l10 10M13 3L3 13" stroke="currentColor" stroke-width="1.8" /></svg>
        </button>
      </li>
    {/each}
  </ul>
  <footer>
    <p class="suma"><span class="voz">{tamano(app.bytesBandeja, app.idioma)}</span> <span class="tenue">{t.bandejaTotal(muestras.length, numero(muestras.length, app.idioma))}</span></p>
    {#if personales}<p>{t.personales(personales, numero(personales, app.idioma))}</p>{/if}
    {#if app.rechazo}<Rechazo />{/if}
    {#if app.puedeRetirar}<button class="boton principal" disabled={app.ocupada || app.asentando} onclick={() => void app.revisar()}>{app.preparando ? t.limpieza.preparando : t.limpieza.revisarBandeja}</button>
    {:else}<p>{t.limpieza.sinRegistro}</p>{/if}
  </footer>
</section>

<style>
  .bandeja { display: flex; flex-direction: column; min-height: 0; flex: 1; }
  header { display: flex; align-items: center; gap: 12px; padding: 12px 12px 9px 18px; border-bottom: 1.5px solid var(--tinta); }
  h2 { font: 640 17px/1.2 var(--datos); flex: 1; }
  ul { flex: 1; overflow-y: auto; min-height: 0; padding: 4px 0; }
  li { display: flex; align-items: center; gap: 12px; padding: 9px 10px 9px 18px; border-bottom: 1px solid var(--linea); }
  .datos { flex: 1; min-width: 0; text-align: left; background: none; border: 0; padding: 0; display: flex; flex-direction: column; line-height: 1.3; }
  .datos:hover .nombre { text-decoration: underline; }
  .nombre { overflow-wrap: anywhere; font-weight: 550; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; overflow: hidden; }
  .tenue { color: var(--tenue); font-size: 13.5px; }
  .fuera { width: 32px; height: 32px; flex: none; display: grid; place-items: center; background: none; border: 0; }
  footer { padding: 12px 18px 16px; border-top: 1.5px solid var(--tinta); display: flex; flex-direction: column; gap: 9px; }
  .suma .voz { font-size: 27px; font-weight: 720; font-stretch: 86%; margin-right: 6px; }
  @media (max-width: 760px), (max-height: 460px) { .bandeja { flex: 1 0 auto; } ul { overflow: visible; } header { position: sticky; top: 0; z-index: 1; background: var(--superficie); } }
</style>
