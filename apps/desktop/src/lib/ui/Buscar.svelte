<script lang="ts">
  import { elegida, OPCIONES, poner, valorDe, type ClaveOpcion } from '../filtros'
  import { app } from '../estado.svelte'
  import { mostrable, numero } from '../formato'
  import Hoja from './Hoja.svelte'
  import Lista, { type Tramo } from './Lista.svelte'

  const l = $derived(app.t.buscar)
  const ingles = $derived(app.idioma === 'en')
  const grandes = $derived(ingles ? 'size:>100MB' : 'tamaño:>100MB')
  if (!app.busqueda) app.busqueda = app.idioma === 'en' ? 'size:>100MB' : 'tamaño:>100MB'
  let campo = $state<HTMLInputElement>()
  $effect(() => campo?.focus())
  /** Lo que se busca: sigue al texto con una pausa mínima. */
  let texto = $state(app.busqueda)
  $effect(() => {
    const v = app.busqueda
    const espera = setTimeout(() => (texto = v), 90)
    return () => clearTimeout(espera)
  })
  let total = $state(-1)
  let dudas = $state.raw<string[]>([])
  async function pedir(q: Tramo) {
    const mio = texto
    const r = await app.fuente.buscar({ texto: mio, ...q })
    if (mio === texto) [total, dudas] = [r.total, r.dudas]
    return { total: r.total, filas: r.hallazgos }
  }
  const CLAVES = Object.keys(OPCIONES) as ClaveOpcion[]
  function cambiar(clave: ClaveOpcion, i: string): void {
    if (i === 'propia') return
    const x = OPCIONES[clave][Number(i)]
    app.busqueda = poner(app.busqueda, clave, i === '' || !x ? '' : ingles ? x.en : x.es, ingles)
  }
</script>

<Hoja titulo={l.titulo} enfocar={false} fija>
  <search>
    <div class="linea">
      <label class="texto"><span class="oculto">{l.campo}</span><input class="campo" type="text" bind:this={campo} bind:value={app.busqueda} placeholder={l.ejemplo} spellcheck="false" autocomplete="off" autocapitalize="off" aria-describedby="cuantos" /></label>
      <button class="enlace" onclick={() => (app.busqueda = grandes)}>{l.grandes}</button>
      <button class="enlace" onclick={() => { app.busqueda = ''; campo?.focus() }}>{l.borrar}</button>
    </div>
    <div class="linea filtros" role="group" aria-label={l.filtros}>
      {#each CLAVES as k (k)}
        {const v = $derived(valorDe(app.busqueda, k))}
        {const i = $derived(elegida(k, v))}
        <label>{l.claves[k]}
          <select value={v ? (i < 0 ? 'propia' : String(i)) : ''} onchange={(e) => cambiar(k, e.currentTarget.value)}>
            <option value="">{l.cualquiera}</option>
            {#if v && i < 0}<option value="propia">{l.tuyo(mostrable(v))}</option>{/if}
            {#each l.opciones[k] as o, j (j)}<option value={String(j)}>{o}</option>{/each}
          </select>
        </label>
      {/each}
      <label>{l.carpeta} <input class="campo carpeta" type="text" spellcheck="false" autocomplete="off" value={valorDe(app.busqueda, 'ruta')} onchange={(e) => (app.busqueda = poner(app.busqueda, 'ruta', e.currentTarget.value, ingles))} /></label>
    </div>
    <p id="cuantos" role="status">{#if total >= 0 && texto.trim()}{l.resultados(total, numero(total, app.idioma))}{#if total === 0}. {l.nadaT}{/if}{/if}{#if dudas.length}{' '}<strong>{l.dudas(dudas.map((d) => `«${mostrable(d)}»`).join(', '))}</strong>{/if}</p>
  </search>
  <Lista {pedir} clave={texto} nombre={l.titulo} nada={l.nada} />
</Hoja>

<style>
  search { display: block; padding: 0 28px; }
  .linea { display: flex; flex-wrap: wrap; align-items: center; gap: 6px 18px; margin-top: 12px; }
  .texto { flex: 1 1 320px; max-width: 720px; }
  .texto .campo { width: 100%; font-size: 17px; }
  .filtros { gap: 4px 16px; margin-top: 8px; font-size: 14px; color: var(--tenue); }
  .filtros label { display: inline-flex; align-items: center; gap: 4px; }
  select { background: var(--fondo); color: var(--tinta); font-weight: 600; border: 0; border-bottom: 1.5px solid var(--linea-fuerte); min-height: 32px; padding: 3px 4px; max-width: 200px; }
  select:hover { background: var(--superficie); }
  .carpeta { min-height: 32px; width: 150px; padding: 3px 8px; color: var(--tinta); }
  #cuantos { min-height: 1.4em; margin: 8px 0; }
  @media (max-width: 1120px) { search { padding: 0 18px; } .filtros { gap: 4px 8px; } select { max-width: 104px; } label:nth-child(2) select { max-width: 134px; } .carpeta { width: 76px; } }
  @media (max-width: 560px) { .filtros label { flex-wrap: wrap; max-width: 100%; } select, label:nth-child(2) select { max-width: 44vw; } }
</style>
