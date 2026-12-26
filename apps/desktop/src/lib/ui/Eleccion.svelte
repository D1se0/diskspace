<script lang="ts">
  import { app } from '../estado.svelte'
  import { mostrable, tamano } from '../formato'

  const t = $derived(app.t)
  const GB = (n: number) => tamano(n, app.idioma)
</script>

<section class="eleccion">
  <h1 class="voz">{t.eleccion.titulo}</h1>
  <p class="entrada">{t.eleccion.entrada}</p>
  {#if app.fallo}
    <div class="fallo" role="alert">
      <p><strong>{t.eleccion.fallo}</strong> {t.eleccion.falloQue}</p>
      <p class="tenue">{mostrable(app.fallo)}</p>
    </div>
  {/if}
  <ul>
    {#each app.ubicaciones as u (u.id)}
      <li>
        <button onclick={() => void app.analizar(u)}>
          <span class="testigo" aria-hidden="true"><span style:height="{u.total ? ((u.total - u.libre) / u.total) * 100 : 0}%"></span></span>
          <span class="datos">
            <span class="voz nombre"><bdi>{mostrable(u.tipo === 'personal' ? t.eleccion.personal : u.ruta === '/' ? t.eleccion.raiz : u.ruta)}</bdi></span>
            <span class="tenue">{#if u.tipo === 'personal'}<bdi>{mostrable(u.ruta)}</bdi>{:else}{t.eleccion.volumen}{u.ruta === '/' ? ' (/)' : ''}, {t.eleccion.libres(GB(u.libre), GB(u.total))}{/if}</span>
          </span>
          <span class="ir">{t.eleccion.analizar}</span>
        </button>
      </li>
    {/each}
  </ul>
  {#if app.disco}<button class="enlace" onclick={() => (app.fase = 'lista')}>{t.eleccion.volver}</button>{/if}
</section>

<style>
  .eleccion { flex: 1; overflow-y: auto; padding: clamp(24px, 7vh, 84px) clamp(20px, 7vw, 120px) 32px; }
  h1 { font-size: clamp(30px, 4vw, 58px); line-height: 1.04; font-weight: 480; letter-spacing: -0.018em; text-wrap: balance; }
  .entrada { margin: 14px 0 30px; font-size: 17px; max-width: 40em; }
  ul { max-width: 860px; border-top: 1.5px solid var(--tinta); margin-bottom: 16px; }
  li { border-bottom: 1px solid var(--linea); }
  li button { width: 100%; display: flex; align-items: center; gap: 20px; padding: 12px 10px 12px 4px; background: none; border: 0; text-align: left; }
  li button:hover { background: var(--superficie); }
  li button:hover .ir { text-decoration: underline; text-underline-offset: 3px; }
  .testigo { width: 26px; height: 60px; flex: none; border: 1.5px solid var(--linea-fuerte); display: flex; align-items: flex-end; }
  .testigo span { width: 100%; background: var(--linea-fuerte); }
  .datos { flex: 1; min-width: 0; }
  .nombre { display: block; font-size: 21px; font-weight: 620; line-height: 1.25; overflow-wrap: anywhere; }
  .tenue { color: var(--tenue); overflow-wrap: anywhere; }
  .ir { font-weight: 600; flex: none; }
  .fallo { max-width: 860px; border: 1.5px solid var(--cinabrio); border-radius: 3px; background: var(--superficie); padding: 12px 16px; margin-bottom: 20px; }
  @media (min-width: 2100px) and (min-height: 1100px) {
    h1 { font-size: 84px; }
    .entrada { font-size: 24px; }
    ul, .fallo { max-width: 1300px; }
    .nombre { font-size: 30px; }
    .tenue, .ir { font-size: 20px; }
    .testigo { width: 36px; height: 84px; }
  }
  @media (forced-colors: active) { .testigo span { background: CanvasText; forced-color-adjust: none; } }
  @media (max-width: 760px), (max-height: 460px) { .eleccion { overflow: visible; } }
</style>
