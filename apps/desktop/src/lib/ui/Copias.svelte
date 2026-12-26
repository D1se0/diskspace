<script lang="ts">
  import type { GrupoCopias } from '../contrato/GrupoCopias'
  import { app, seleccionable } from '../estado.svelte'
  import { edad, mostrable, numero, tamano } from '../formato'
  import Hoja from './Hoja.svelte'
  import Muestra from './Muestra.svelte'

  const t = $derived(app.t)
  const l = $derived(app.t.copias)
  const MINIMOS = [1e6, 10e6, 100e6]
  let minimo = $state(app.copias?.minimo ?? 1e6)
  const c = $derived(app.copias)
  const b = (n: number) => tamano(n, app.idioma)
  const n = (x: number) => numero(x, app.idioma)
  const a = $derived(app.avanceCopias)
  const peso = $derived((c?.grupos ?? []).reduce((s, g) => s + g.copias.reduce((u, x) => u + (app.marcadas.has(x.capa.id) ? x.capa.recuperable : 0), 0), 0))
  const quedan = (g: GrupoCopias) => g.copias.filter((x) => !app.marcadas.has(x.capa.id)).length

  function marcar(id: number, si: boolean): void {
    const s = new Set(app.marcadas)
    if (si) s.add(id)
    else s.delete(id)
    app.marcadas = s
  }
  /** De cada grupo se queda la primera, y también lo que no se puede retirar. */
  function sobrantes(): void {
    app.marcadas = new Set((c?.grupos ?? []).flatMap((g) => g.copias.slice(1).filter((x) => seleccionable(x.capa)).map((x) => x.capa.id)))
  }
</script>

{#snippet acciones()}
  {#if c}
    <button class="enlace" onclick={sobrantes}>{l.marcarTodas}</button>
    <button class="enlace" disabled={!app.marcadas.size} onclick={() => (app.marcadas = new Set())}>{l.desmarcar}</button>
  {/if}
{/snippet}
{#snippet pie()}
  <p><strong class="voz total">{b(peso)}</strong> {l.marcadas(app.marcadas.size, n(app.marcadas.size))}</p>
  <button class="boton principal" disabled={app.ocupada || !app.puedeRetirar} onclick={() => void app.preparar(() => app.fuente.planificarCopias([...app.marcadas]))}>{app.preparando ? t.limpieza.preparando : t.limpieza.revisarBandeja}</button>
{/snippet}

<Hoja titulo={l.titulo} entrada={l.entrada} acciones={c?.grupos.length ? acciones : undefined} pie={app.marcadas.size ? pie : undefined}>
  {#if app.comparando}
    <div class="marcha">
      <div role="status"><h2>{l.buscando}</h2></div>
      {#if a?.total}
        <progress max={a.total} value={a.hechos} aria-label={l.buscando}></progress>
        <p>{l.van(n(a.hechos), n(a.total), b(a.leido))}</p>
      {:else}<progress aria-label={l.buscando}></progress><p>{l.reuniendo}</p>{/if}
      <button class="boton" onclick={() => void app.detenerCopias()}>{l.detener}</button>
    </div>
  {:else}
    <div class="pedir">
      <label>{l.minimo} <select bind:value={minimo}>{#each MINIMOS as m (m)}<option value={m}>{b(m)}</option>{/each}</select></label>
      <button class={['boton', { principal: !c }]} disabled={app.ocupada} onclick={() => void app.buscarCopias(minimo)}>{c ? l.otra : l.buscar}</button>
    </div>
    <p class="tenue alcance">{l.alcance}</p>
    {#if c}
      <div role="status">
        {#if !c.grupos.length}<h2 class="nada">{l.nada}</h2><p>{l.nadaT(n(c.revisados))}</p>
        {:else}<h2 class="sobra voz">{c.esMaximo ? l.sobraMaximo(b(c.sobrante)) : l.sobra(b(c.sobrante))}</h2>{/if}
        {#if c.cancelado}<p>{l.detenido}</p>{/if}
        {#if c.sinLeer}<p>{l.sinLeer(c.sinLeer, n(c.sinLeer))}</p>{/if}
        {#if c.grupos.length && c.esMaximo}<p>{l.clones}</p>{/if}
        {#if c.total > c.grupos.length}<p>{l.mas(n(c.grupos.length), n(c.total))}</p>{/if}
      </div>
      <ul class="filas">
        {#each c.grupos as g (g.id)}
          {const cabeza = $derived(g.copias[0]!.capa)}
          <li class="grupo">
            <Muestra textura={cabeza.veredicto} categoria={cabeza.categoria} clave="g{g.id}" ancho={30} alto={42} />
            <fieldset>
              <legend><span class="nombre"><bdi>{mostrable(app.nombre(cabeza.nombre))}</bdi></span> <span class="tenue">{l.grupo(n(g.copias.length), b(g.bytes))}</span></legend>
              {#each g.copias as x (x.capa.id)}
                {const fuera = $derived(app.marcadas.has(x.capa.id))}
                {const ultima = $derived(!fuera && quedan(g) === 1)}
                {const no = $derived(!seleccionable(x.capa))}
                <div class="copia">
                  <label><input type="checkbox" checked={fuera} disabled={no || ultima} onchange={(e) => marcar(x.capa.id, e.currentTarget.checked)} /> <span class="accion">{l.retirar}</span> <bdi class="donde">{mostrable(x.ruta)}</bdi></label>
                  <span class="tenue">{edad(x.capa.fecha, app.ahora, app.idioma)}</span>
                  <span class={['destino', { queda: !fuera }]}>{fuera ? l.sale : no ? l.noSePuede : ultima ? l.ultima : l.queda}</span>
                  <button class="enlace" aria-label="{t.verFicha}: {mostrable(x.ruta)}" onclick={() => (app.fichaDe = x.capa)}>{t.verFicha}</button>
                </div>
              {/each}
            </fieldset>
          </li>
        {/each}
      </ul>
    {/if}
  {/if}
</Hoja>

<style>
  .pedir { display: flex; flex-wrap: wrap; align-items: center; gap: 10px 20px; margin-top: 16px; }
  select { background: var(--fondo); font-weight: 600; border: 0; border-bottom: 1.5px solid var(--linea-fuerte); min-height: 34px; padding: 4px; }
  .alcance { margin-top: 8px; max-width: 52em; }
  .marcha { margin-top: 24px; max-width: 520px; display: grid; gap: 10px; justify-items: start; }
  progress { width: 100%; height: 10px; accent-color: var(--accion); }
  .sobra { margin-top: 20px; font: 560 clamp(20px, 1.9vw, 27px)/1.2 var(--voz); }
  .grupo { display: grid; grid-template-columns: 30px minmax(0, 1fr); gap: 14px; padding: 12px 0; }
  fieldset { border: 0; margin: 0; padding: 0; min-width: 0; }
  legend { padding: 0; }
  .copia { display: grid; grid-template-columns: minmax(0, 1fr) 110px 190px auto; gap: 4px 14px; align-items: center; min-height: 32px; }
  .copia label { display: flex; align-items: center; gap: 9px; min-width: 0; }
  .accion { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
  .donde { overflow-wrap: anywhere; }
  .destino { font-weight: 600; font-size: 14px; line-height: 1.25; }
  .queda { font-weight: 400; }
  .total { font-size: 22px; margin-right: 6px; }
  @media (max-width: 1120px) { .copia { grid-template-columns: minmax(0, 1fr) auto auto; padding: 5px 0; } .copia label { grid-column: 1 / -1; } .copia .tenue { padding-left: 27px; } }
  @media (max-width: 560px) { .copia { grid-template-columns: minmax(0, 1fr) auto; } .copia .destino { grid-column: 1 / -1; padding-left: 27px; } }
</style>
