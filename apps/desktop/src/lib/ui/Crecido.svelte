<script lang="ts">
  import type { Cambio } from '../contrato/Cambio'
  import type { Comparacion } from '../contrato/Comparacion'
  import type { Foto } from '../contrato/Foto'
  import { app, rechazoDe } from '../estado.svelte'
  import { hora, mostrable, tamano } from '../formato'
  import Hoja from './Hoja.svelte'

  const t = $derived(app.t)
  const l = $derived(app.t.crecido)
  let fotos = $state.raw<Foto[] | null>(null)
  let id = $state<number | null>(null)
  let c = $state.raw<Comparacion | null>(null)
  let olvidando = $state(false)
  async function leer(): Promise<void> {
    try {
      fotos = await app.fuente.fotos()
      if (!fotos.some((f) => f.id === id)) id = fotos[0]?.id ?? null
      if (id === null) c = null
    } catch (e) {
      app.rechazo = rechazoDe(e)
    }
  }
  $effect(() => {
    void app.version
    void leer()
  })
  $effect(() => {
    void app.version
    const pedida = id
    if (pedida !== null) app.fuente.comparar(pedida).then((x) => id === pedida && (c = x), (e) => (app.rechazo = rechazoDe(e)))
  })
  async function olvidar(): Promise<void> {
    try {
      await app.fuente.olvidarFotos()
      olvidando = false
      await leer()
    } catch (e) {
      app.rechazo = rechazoDe(e)
    }
  }
  const b = (n: number) => tamano(Math.abs(n), app.idioma)
  const signo = (n: number) => `${n < 0 ? '−' : '+'}${b(n)}`
  const total = $derived(c ? c.enDisco - c.antes.enDisco : 0)
  const tope = $derived(Math.max(1, ...(c?.cambios ?? []).map((x) => Math.abs(x.diferencia))))
  const relato = (x: Cambio) => (x.antes === null ? l.aparecio(b(x.ahora ?? 0)) : x.ahora === null ? l.desaparecio(b(x.antes)) : l.deA(b(x.antes), b(x.ahora)))
</script>

{#snippet acciones()}
  <label>{l.desde} <select bind:value={id}>{#each fotos ?? [] as f (f.id)}<option value={f.id}>{hora(f.fecha, app.idioma)}</option>{/each}</select></label>
{/snippet}

<Hoja titulo={l.titulo} entrada={l.entrada} acciones={fotos?.length ? acciones : undefined}>
  {#if fotos && !fotos.length}<h2 class="nada">{l.primero}</h2><p>{l.primeroT}</p>
  {:else if c}
    <div role="status"><h2 class="total voz">{total > 0 ? l.mas(b(total)) : total < 0 ? l.menos(b(total)) : l.igual}</h2></div>
    <p>{l.deA(b(c.antes.enDisco), b(c.enDisco))}</p>
    {#if c.cambios.length}<ul class="filas">
      {#each c.cambios as x (x.ruta)}
        <li>
          <p class="peso voz">{signo(x.diferencia)}</p>
          <div class="barra" aria-hidden="true"><span class={x.diferencia < 0 ? 'baja' : 'sube'} style:width="{(Math.abs(x.diferencia) / tope) * 50}%"></span></div>
          <div>
            {#if x.capa}{const capa = $derived(x.capa)}<button class="nombre ver" title={t.verFicha} onclick={() => (app.fichaDe = capa)}><bdi>{mostrable(x.ruta)}</bdi></button>{:else}<p class="nombre"><bdi>{mostrable(x.ruta)}</bdi></p>{/if}
            <p class="tenue">{relato(x)}</p>
          </div>
        </li>
      {/each}
    </ul>{:else}<p class="nada">{l.nada}</p>{/if}
    {#if c.resto}<p class="resto">{l.resto(signo(c.resto), b(c.minimo))}</p>{/if}
    <div class="olvidar">
      {#if olvidando}<p>{l.olvidarT}</p><button class="boton" onclick={() => void olvidar()}>{l.olvidarSi}</button> <button class="enlace" onclick={() => (olvidando = false)}>{l.olvidarNo}</button>
      {:else}<button class="enlace" onclick={() => (olvidando = true)}>{l.olvidar}</button>{/if}
    </div>
  {/if}
</Hoja>

<style>
  select { background: var(--fondo); font-weight: 600; border: 0; border-bottom: 1.5px solid var(--linea-fuerte); min-height: 34px; padding: 4px; }
  .total { margin-top: 20px; font: 560 clamp(20px, 1.9vw, 27px)/1.2 var(--voz); }
  li { display: grid; grid-template-columns: 96px minmax(120px, 280px) minmax(0, 1fr); gap: 18px; align-items: center; padding: 10px 0; }
  /* El centro es «igual que antes»: a la derecha crece y a la izquierda mengua. */
  .barra { position: relative; height: 18px; background: linear-gradient(var(--linea-fuerte), var(--linea-fuerte)) center / 1.5px 100% no-repeat; }
  .barra span { position: absolute; top: 2px; bottom: 2px; min-width: 3px; }
  .sube { left: 50%; background: var(--tinta); }
  .baja { right: 50%; border: 1.5px solid var(--tinta); }
  .ver { background: none; border: 0; padding: 0; text-align: left; }
  .ver:hover { text-decoration: underline; }
  .resto { margin-top: 12px; }
  .olvidar { margin-top: 26px; display: flex; flex-wrap: wrap; align-items: center; gap: 6px 16px; }
  .olvidar p { flex-basis: 100%; }
  @media (max-width: 1120px) { li { grid-template-columns: 82px 110px minmax(0, 1fr); gap: 12px; } }
  @media (forced-colors: active) { .sube { background: CanvasText; forced-color-adjust: none; } .barra { border-left: 0; background: none; } .barra::before { content: ''; position: absolute; left: 50%; top: 0; bottom: 0; border-left: 1.5px solid CanvasText; } }
</style>
