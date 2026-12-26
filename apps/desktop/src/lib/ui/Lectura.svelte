<script lang="ts">
  import { app } from '../estado.svelte'
  import { mostrable, numero, tamano } from '../formato'

  const t = $derived(app.t)
  const titulo = $derived(app.fase === 'pausada' ? t.lectura.pausa : app.fase === 'comprobando' ? t.lectura.comprobando : t.lectura.titulo)
</script>

<!-- Se anuncia el cambio de estado, no cada cifra. -->
<h1 class="voz"><span role="status">{titulo}{app.avance && app.fase !== 'comprobando' ? ':' : ''}</span> {#if app.avance && app.fase !== 'comprobando'}<span class="cifra">{tamano(app.avance.enDisco, app.idioma)}</span>{/if}</h1>
<p class="leidos">{t.lectura.leidos(numero(app.avance?.elementos ?? 0, app.idioma))}</p>
<p class="zona">
  {#if app.fase === 'comprobando'}{t.lectura.comprobandoQue}
  {:else if app.avance?.zona}<span class="tenue">{t.lectura.ahora}:</span> <bdi>{mostrable(app.avance.zona)}</bdi>{/if}
</p>
{#if app.fase !== 'comprobando'}
  <div class="acciones">
    <button class="boton principal" disabled={app.parando} onclick={() => void app.pausar(app.fase !== 'pausada')}>{app.fase === 'pausada' ? t.lectura.seguir : t.lectura.pausar}</button>
    <button class="boton" disabled={app.parando} onclick={() => void app.detener()}>{t.lectura.detener}</button>
  </div>
{/if}

<style>
  /* El titular deja pasar el puntero al mapa salvo en su contenido. */
  h1, .leidos, .zona, .acciones { pointer-events: auto; width: fit-content; }
  h1 { font-size: clamp(28px, 3.5vw, 50px); line-height: 1.04; font-weight: 480; letter-spacing: -0.018em; max-width: 17em; text-wrap: balance; }
  .cifra { font-weight: 780; font-stretch: 118%; white-space: nowrap; }
  .leidos { margin-top: 12px; font-size: 17px; }
  /* Dos líneas reservadas: el titular no salta al cambiar de carpeta. */
  .zona { max-width: 44em; height: 2.8em; overflow: hidden; overflow-wrap: anywhere; }
  .tenue { color: var(--tenue); }
  .acciones { display: flex; flex-wrap: wrap; gap: 10px; margin-top: 12px; }
</style>
