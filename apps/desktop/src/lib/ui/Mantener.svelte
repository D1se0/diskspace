<script lang="ts">
  import { untrack } from 'svelte'
  import { app } from '../estado.svelte'

  /** Botón de una acción sin vuelta atrás: se mantiene pulsado, o se pulsa dos veces con el teclado. */
  let { etiqueta, accion, desactivado = false }: { etiqueta: string; accion: () => void; desactivado?: boolean } = $props()
  const t = $derived(app.t.limpieza)
  const ESPERA = 1500
  const id = $props.id()
  let pulsando = $state(false)
  /** Primera pulsación de teclado o lector de pantalla. */
  let armado = $state(false)
  let reloj: ReturnType<typeof setTimeout> | undefined
  let desde = 0

  $effect(() => () => clearTimeout(reloj))
  $effect(() => {
    // Si cambia lo que se va a borrar, hay que empezar de nuevo.
    void etiqueta
    untrack(soltar)
  })

  function pulsar(ev: PointerEvent): void {
    if (ev.button !== 0 || desactivado) return
    soltar()
    pulsando = true
    reloj = setTimeout(() => {
      soltar()
      accion()
    }, ESPERA)
  }
  function soltar(): void {
    clearTimeout(reloj)
    pulsando = armado = false
  }
  function activar(ev: MouseEvent): void {
    // `detail` es 0 cuando no viene de un puntero.
    if (ev.detail !== 0 || desactivado) return
    if (armado) {
      // Una pulsación doble involuntaria no cuenta como confirmación.
      if (performance.now() - desde < 400) return
      soltar()
      accion()
      return
    }
    armado = true
    desde = performance.now()
    reloj = setTimeout(() => (armado = false), 10_000)
  }
</script>

<button class={['mantener', { pulsando, armado }]} disabled={desactivado} aria-describedby="{id}-pista"
  onpointerdown={pulsar} onpointerup={() => pulsando && soltar()} onpointerleave={() => pulsando && soltar()} onpointercancel={soltar}
  onclick={activar} onkeydown={(ev) => { if (ev.repeat && (ev.key === 'Enter' || ev.key === ' ')) ev.preventDefault() }} onblur={soltar} oncontextmenu={(ev) => ev.preventDefault()}>
  <span class="relleno" aria-hidden="true"></span>
  <span class="texto">{armado ? `${t.otraVez}: ${etiqueta}` : etiqueta}</span>
</button>
<p id="{id}-pista" class="pista">{t.manten}</p>
<span class="oculto" aria-live="assertive">{armado ? t.otraVez : ''}</span>

<style>
  .mantener { position: relative; overflow: hidden; width: 100%; min-height: 44px; padding: 9px 16px; border: 1.5px solid var(--cinabrio); border-radius: 3px; background: transparent; font-weight: 600; touch-action: none; user-select: none; -webkit-user-select: none; }
  .mantener:disabled { border-color: var(--linea); color: var(--tenue); }
  .relleno { position: absolute; inset: 0; background: var(--cinabrio); opacity: 0.26; transform: scaleX(0); transform-origin: left; }
  .pulsando .relleno { transform: scaleX(1); transition: transform 1.5s linear; }
  .armado { outline: 3px solid var(--cinabrio); outline-offset: 2px; }
  .texto { position: relative; }
  .pista { margin-top: 9px; font-size: 13.5px; color: var(--tenue); }
  @media (forced-colors: active) { .relleno { background: Highlight; opacity: 0.5; forced-color-adjust: none; } }
</style>
