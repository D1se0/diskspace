<script lang="ts">
  import { untrack } from 'svelte'
  import { app, SECCIONES, TAMANOS, VEREDICTOS } from './lib/estado.svelte'
  import { hora, MANDO, mostrable, numero, tamano } from './lib/formato'
  import { columnas, inicioFilas } from './lib/mapa/geometria'
  import Ajustes from './lib/ui/Ajustes.svelte'
  import Bandeja from './lib/ui/Bandeja.svelte'
  import Buscar from './lib/ui/Buscar.svelte'
  import Copias from './lib/ui/Copias.svelte'
  import Crecido from './lib/ui/Crecido.svelte'
  import Desenlace from './lib/ui/Desenlace.svelte'
  import Eleccion from './lib/ui/Eleccion.svelte'
  import FichaMuestra from './lib/ui/FichaMuestra.svelte'
  import Historial from './lib/ui/Historial.svelte'
  import Ignorados from './lib/ui/Ignorados.svelte'
  import Informe from './lib/ui/Informe.svelte'
  import Lectura from './lib/ui/Lectura.svelte'
  import Leyenda from './lib/ui/Leyenda.svelte'
  import Lista from './lib/ui/Lista.svelte'
  import Mapa from './lib/ui/Mapa.svelte'
  import Novedad from './lib/ui/Novedad.svelte'
  import Muestra from './lib/ui/Muestra.svelte'
  import Objetivo from './lib/ui/Objetivo.svelte'
  import Proyectos from './lib/ui/Proyectos.svelte'
  import Rechazo from './lib/ui/Rechazo.svelte'
  import Revision from './lib/ui/Revision.svelte'
  import { recoger } from './lib/ui/foco'
  import { apariencia } from './lib/ui/apariencia.svelte'

  const t = $derived(app.t)
  const oscuroSistema = matchMedia('(prefers-color-scheme: dark)')
  let sistemaOscuro = $state(oscuroSistema.matches)
  oscuroSistema.addEventListener('change', (e) => (sistemaOscuro = e.matches))

  // Antes de pintar: los lienzos leen estos colores.
  $effect.pre(() => {
    document.documentElement.dataset.tema = app.tema === 'auto' ? (sistemaOscuro ? 'oscuro' : 'claro') : app.tema
    untrack(() => apariencia.version++)
  })
  $effect(() => {
    document.documentElement.lang = app.idioma === 'en' ? 'en' : 'es'
    localStorage.setItem('idioma', app.idioma)
    localStorage.setItem('tema', app.tema)
    localStorage.setItem('vista', app.vista)
  })
  void app.iniciar()
  if (app.texto !== 100) app.ampliar(app.texto)

  let anchoMesa = $state(0)
  let altoTitular = $state(0)
  const abierto = $derived(app.camino.length > 0)
  /** El titular empieza en una columna del mapa, sobre los testigos más bajos. */
  const xTitular = $derived.by(() => {
    if (abierto || !enMapa || apariencia.estrecha) return 0
    // Al leer aparecen testigos: con un número fijo, los botones no se mueven bajo el puntero.
    const cols = columnas(anchoMesa, app.leyendo ? 7 : app.zonas.length)
    const pide = Math.min(Math.max(690, anchoMesa * 0.42), anchoMesa * 0.74)
    let x = cols[1]?.x ?? cols[0]?.x ?? 0
    for (const c of cols) if (anchoMesa - c.x >= pide) x = Math.max(x, c.x)
    return cols.length < 3 ? Math.max(x, 74) : x
  })
  const vacio = $derived(app.fase === 'lista' && app.zonas.length === 0)
  const enMapa = $derived(app.vista === 'mapa' || app.leyendo)
  const maximo = $derived(app.propuesta.some((c) => c.recuperableEsMaximo))
  const pocoLibre = $derived(app.disco !== null && app.disco.libre < app.disco.total * 0.08)
  const listos = $derived(app.propuesta.reduce((n, c) => n + c.recuperable, 0))
  const lateral = $derived(app.fichaDe ? 'ficha' : app.seleccion.size && app.bandejaAbierta ? 'bandeja' : null)
  const nombrePaso = (p: (typeof app.camino)[number]) => (p.desde ? t.sedimento : mostrable(p.capa.padre === null ? t.zonas[p.capa.zona] : app.nombre(p.capa.nombre)))

  const enMarcha = $derived(app.trabajo?.accion)
  // El botón que se pulsó puede haber desaparecido con lo que hacía.
  $effect(() => {
    void [app.fase, app.pantalla, enMarcha, app.desenlace, app.ocupada]
    const espera = setTimeout(recoger, 60)
    return () => clearTimeout(espera)
  })
  const contado = $derived(app.aviso === t.limpieza.deshecho || app.aviso === t.lectura.lista ? 'aviso' : undefined)

  // En una columna, lo nuevo aparece arriba: que no quede fuera de la vista.
  $effect(() => {
    void [app.pantalla, app.fase, app.desenlace, app.camino]
    if (untrack(() => apariencia.estrecha)) scrollTo(0, 0)
  })

  let notas = $state<HTMLDetailsElement>()
  function tecla(ev: KeyboardEvent): void {
    if ((ev.ctrlKey || ev.metaKey) && app.fuente.ampliar && ['+', '=', '-', '0'].includes(ev.key)) {
      ev.preventDefault()
      const i = TAMANOS.findIndex((n) => n === app.texto) + (ev.key === '-' ? -1 : 1)
      app.ampliar(ev.key === '0' ? 100 : (TAMANOS[Math.max(0, Math.min(TAMANOS.length - 1, i))] ?? 100))
      return
    }
    if (ev.key === 'Escape' && notas?.open) {
      notas.open = false
      return
    }
    if ((ev.ctrlKey || ev.metaKey) && ev.key.toLowerCase() === 'f' && app.fase === 'lista' && app.pantalla !== 'revision') {
      ev.preventDefault()
      void app.ir('buscar')
    } else if (app.pantalla !== 'disco') {
      if (ev.key !== 'Escape') return
      if (app.fichaDe) app.fichaDe = null
      else app.cerrarPantalla()
    } else if ((ev.ctrlKey || ev.metaKey) && ev.key.toLowerCase() === 'l') {
      ev.preventDefault()
      app.vista = app.vista === 'mapa' ? 'lista' : 'mapa'
    } else if (ev.key === 'Escape' && !app.leyenda) {
      if (app.fichaDe) app.fichaDe = null
      else if (abierto) app.volverA(app.camino.length - 1)
    }
  }
</script>

<svelte:window onkeydown={tecla} />

<div class="app">
  <header class="barra">
    <span class="marca voz">Diskspace</span>
    {#if app.leyendo && app.ubicacion}<p class="disco"><strong><bdi>{app.ubicacion.ruta === '/' ? t.eleccion.raiz : mostrable(app.ubicacion.ruta)}</bdi></strong></p>
    {:else if app.disco && app.fase === 'lista'}
      <p class="disco"><strong><bdi>{mostrable(app.nombre(app.disco.nombre))}</bdi></strong>
        <span>{t.ocupado(tamano(app.disco.total - app.disco.libre, app.idioma), tamano(app.disco.total, app.idioma))}</span>
        {#if app.disco.noAccesible}<span class="tenue extra">{t.noAccesible(tamano(app.disco.noAccesible, app.idioma))}</span>{/if}
        <span class="tenue extra">{t.lectura.analizado(hora(app.disco.analizado, app.idioma))}</span>
      </p>
    {:else}<span class="disco"></span>{/if}
    <div class="mandos">
      {#if app.fase === 'vacia' && app.pantalla === 'disco' && app.puedeRetirar}<button class="enlace otra" disabled={app.ocupada} onclick={() => void app.verHistorial()}>{t.limpieza.historial}</button>{/if}
      {#if app.fase === 'lista' && app.pantalla === 'disco'}
      <button class="enlace otra" disabled={app.ocupada} onclick={() => void app.elegir()}>{t.eleccion.otra}</button>
      <div class="vistas" role="group" aria-label={t.vista}>
        <button aria-pressed={app.vista === 'mapa'} onclick={() => (app.vista = 'mapa')}>{t.mapa}</button>
        <button aria-pressed={app.vista === 'lista'} aria-keyshortcuts="{MANDO}+L" onclick={() => (app.vista = 'lista')}>{t.lista}</button>
      </div>
      {/if}
      <Ajustes />
    </div>
  </header>

  {#if app.fase === 'lista' && app.pantalla !== 'revision'}
    <nav class="secciones" aria-label={t.secciones}>
      {#each SECCIONES as s (s)}
        {#if s !== 'historial' || app.puedeRetirar}<button data-seccion={s} aria-current={app.pantalla === s ? 'page' : undefined} aria-keyshortcuts={s === 'buscar' ? `${MANDO}+F` : undefined} disabled={app.ocupada} onclick={() => void app.ir(s)}>{t.pestanas[s]}</button>{/if}
      {/each}
    </nav>
  {/if}
  {#if app.viejo && app.fase === 'lista' && app.pantalla !== 'revision' && app.disco}
    <div class="aviso" role="status">
      <div><p>{t.viejo(hora(app.disco.analizado, app.idioma))}</p></div>
      <button class="boton" disabled={app.ocupada} onclick={() => void app.repetir()}>{t.eleccion.otra}</button>
      <button class="enlace" onclick={() => (app.viejoVisto = true)}>{t.cerrar}</button>
    </div>
  {/if}
  {#if app.registro && app.pantalla === 'disco' && !app.leyendo}
    {const r = $derived(app.registro)}
    {#if r.fallo || r.danado || r.reconciliadas.length}
      <div class="aviso" role="status">
        <div>
          {#if r.fallo}<p>{t.limpieza.sinRegistro} <span class="tenue">{t.limpieza.tecnico}: <bdi>{mostrable(r.fallo)}</bdi></span></p>{/if}
          {#if r.reconciliadas.length}<p>{t.limpieza.aMedias(r.reconciliadas.length)}</p>{/if}
          {#if r.danado}<p>{t.limpieza.danado(mostrable(r.danado))}</p>{/if}
        </div>
        {#if r.reconciliadas.length}<button class="boton" onclick={() => void app.verHistorial()}>{t.limpieza.verHistorial}</button>{/if}
        {#if !r.fallo}<button class="enlace" onclick={() => (app.registro = { reconciliadas: [], danado: null, fallo: null })}>{t.cerrar}</button>{/if}
      </div>
    {/if}
  {/if}
  {#if app.pantalla === 'disco' && !app.leyendo}<Novedad />{/if}
  <main>
    {#if app.pantalla === 'revision' && app.plan}<Revision />
    {:else if app.pantalla === 'historial'}<Historial />
    {:else if app.fase === 'vacia'}<Eleccion />{:else}
    {#if app.pantalla === 'objetivo'}<Objetivo />
    {:else if app.pantalla === 'buscar'}<Buscar />
    {:else if app.pantalla === 'copias'}<Copias />
    {:else if app.pantalla === 'proyectos'}<Proyectos />
    {:else if app.pantalla === 'crecido'}<Crecido />
    {:else if app.pantalla === 'ignorados'}<Ignorados />
    {:else if app.pantalla === 'informe'}<Informe />
    {:else}
    <div class={['mesa', { lista: !enMapa }]} bind:clientWidth={anchoMesa}>
      {#if enMapa && !vacio}
        <div class="marco"><Mapa titular={{ x: xTitular, alto: apariencia.estrecha ? 0 : altoTitular }} /></div>
      {/if}
      {#if app.disco || app.leyendo}
        <div class={['titular', { abierto, informa: !!app.desenlace }]} style:left="{enMapa ? xTitular : 0}px" style:padding-left={abierto && app.vista === 'mapa' && !apariencia.estrecha ? `${inicioFilas(anchoMesa)}px` : undefined} bind:clientHeight={altoTitular}>
          {#if app.leyendo}<Lectura />
          {:else if abierto}
            {const ultimo = $derived(app.camino.at(-1)!)}
            <nav aria-label={t.ruta}>
              <button class="enlace" onclick={() => app.volverA(0)}>{t.inicio}</button>
              {#each app.camino.slice(0, -1) as p, i (i)}
                <span aria-hidden="true">/</span><button class="enlace paso" onclick={() => app.volverA(i + 1)}><bdi>{nombrePaso(p)}</bdi></button>
              {/each}
            </nav>
            <h1 class="voz nivel" tabindex="-1"><bdi>{nombrePaso(ultimo)}</bdi> <span class="cifra">{tamano(ultimo.contenido.bytes, app.idioma)}</span></h1>
          {:else if vacio}
            <h1 class="voz" tabindex="-1" aria-describedby={contado}>{t.titularVacio}</h1>
            <p class="detalle">{t.vacioDetalle}</p>
          {:else}
            {#if listos > 0}<h1 class="voz" tabindex="-1" aria-describedby={contado}>{t.titularA}{maximo ? t.hasta('') : ''}<span class="cifra">{tamano(listos, app.idioma)}</span>{t.titularB}</h1>
            {:else}<h1 class="voz" tabindex="-1" aria-describedby={contado}>{t.titularNada}</h1><p class="detalle">{t.toca}</p>{/if}
            {#if pocoLibre && app.disco}<p class="detalle">{t.lectura.pocoLibre(tamano(app.disco.libre, app.idioma))}</p>{/if}
          {/if}
          {#if app.desenlace && !abierto && !app.leyendo}<Desenlace />{/if}
          {#if app.rechazo && !abierto && !app.leyendo && !lateral}<div class="suelta"><Rechazo /></div>{/if}
          {#if !abierto && !app.leyendo && app.resumen}
            {#if app.resumen.desconectado}<p class="detalle nota">{t.desconectado}</p>
            {:else if app.resumen.cancelado}<p class="detalle nota">{t.lectura.parcial}</p>
            {:else if app.resumen.problemas}
              <details class="nota" bind:this={notas}>
                <summary>{t.lectura.problemas(app.resumen.problemas, numero(app.resumen.problemas, app.idioma))}</summary>
                <div class="lugares">{#if app.resumen.sinPermiso}<p>{t.lectura.permisos(numero(app.resumen.sinPermiso, app.idioma))}</p>{/if}
                <ul>{#each app.resumen.ejemplos.slice(0, 5) as e, i (i)}<li><bdi>{mostrable(e)}</bdi></li>{/each}{#if app.resumen.problemas > 5}<li>{t.lectura.y}</li>{/if}</ul></div>
              </details>
            {/if}
          {/if}
          {#if !vacio && !abierto && !app.leyendo}
            <div class="desglose" role="group" aria-label={t.filtro}>
              {#each VEREDICTOS as v (v)}
                {#if app.porVeredicto[v] > 0}
                  <button aria-pressed={app.filtro === v} onclick={() => (app.filtro = app.filtro === v ? null : v)}>
                    <Muestra textura={v} mineral="basalto" clave={v} ancho={28} alto={34} />
                    <span><span class="voz valor">{tamano(app.porVeredicto[v], app.idioma)}</span><span class="que">{t.veredictos[v]}</span></span>
                  </button>
                {/if}
              {/each}
            </div>
          {/if}
          {#if !vacio && !app.leyendo}
            <div class="acciones">
              {#if !abierto && listos > 0}
                <button class="boton principal" disabled={app.ocupada || app.asentando || !app.puedeRetirar} onclick={() => void app.revisarPropuesta()}>{app.preparando ? t.limpieza.preparando : t.revisar}</button>
              {/if}
              {#if !abierto}<button class="enlace" disabled={app.ocupada || app.asentando} onclick={() => void app.ir('objetivo')}>{t.objetivo.concreta}</button>{/if}
              {#if abierto}<button class="boton" onclick={() => app.volverA(app.camino.length - 1)}>{t.volver}</button>{/if}
              {#if app.vista === 'mapa'}<button class="enlace" onclick={() => (app.leyenda = true)}>{t.leyenda}</button>{/if}
            </div>
          {/if}
        </div>
      {/if}
      {#if !enMapa && app.disco && !vacio}<Lista />{/if}
    </div>
    {/if}
    {#if !lateral && app.seleccion.size}
      <button  class={['resumen', 'suelto', { baja: app.pantalla !== 'disco' }]} onclick={() => (app.bandejaAbierta = true)}><span>{t.bandeja}: {t.bandejaTotal(app.seleccion.size, String(app.seleccion.size))}</span><strong class="voz">{tamano(app.bytesBandeja, app.idioma)}</strong></button>
    {/if}
    {#if lateral}
      <aside>
        {#if lateral === 'ficha'}
          <FichaMuestra />
          {#if app.seleccion.size}
            <button class="resumen" onclick={() => { app.fichaDe = null; app.bandejaAbierta = true }}><span>{t.bandeja}: {t.bandejaTotal(app.seleccion.size, String(app.seleccion.size))}</span><strong class="voz">{tamano(app.bytesBandeja, app.idioma)}</strong></button>
          {/if}
        {:else}<Bandeja />{/if}
      </aside>
    {/if}
    {/if}
  </main>
  {#if app.fuente.simulada}<p class="ejemplo">{t.ejemplo}</p>{/if}
</div>
<p class="oculto" id="aviso" aria-live="polite">{app.aviso}</p>
{#if app.fase === 'lista' && !vacio && app.pantalla === 'disco'}<Leyenda />{/if}

<style>
  .app { height: 100%; display: flex; flex-direction: column; }
  .barra { display: flex; align-items: center; gap: 22px; padding: 0 16px 0 20px; min-height: 52px; border-bottom: 1px solid var(--linea); }
  .marca { font-weight: 800; font-stretch: 125%; font-size: 15px; letter-spacing: 0.04em; }
  .disco { flex: 1; min-width: 0; display: flex; flex-wrap: wrap; column-gap: 12px; font-size: 14px; line-height: 1.25; }
  .disco > * { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; max-width: 100%; }
  .disco strong { font-weight: 650; }
  .secciones { display: flex; flex-wrap: wrap; gap: 0 4px; padding: 0 12px; border-bottom: 1px solid var(--linea); }
  .secciones button { background: none; border: 0; border-bottom: 3px solid transparent; padding: 7px 8px 4px; min-height: 36px; font-size: 14px; white-space: nowrap; }
  .secciones button:hover:not(:disabled) { border-color: var(--linea-fuerte); }
  .secciones button[aria-current] { border-color: var(--tinta); font-weight: 650; }
  .tenue { color: var(--tenue); }
  .mandos { display: flex; align-items: center; gap: 8px; flex: none; }
  .vistas { display: flex; border: 1.5px solid var(--linea-fuerte); border-radius: 3px; margin-right: 6px; }
  .vistas button { border: 0; background: none; padding: 5px 15px; min-height: 31px; font-weight: 600; }
  .vistas button[aria-pressed='true'] { background: var(--accion); color: var(--sobre-accion); }
  main { flex: 1; min-height: 0; display: flex; position: relative; overflow: hidden; }
  .marco { display: contents; }
  .mesa { flex: 1; min-width: 0; position: relative; display: flex; flex-direction: column; overflow: hidden; }
  .titular { position: absolute; top: 0; right: 0; padding: 22px 24px 14px 0; z-index: 1; pointer-events: none; }
  .titular > :global(*) { pointer-events: auto; width: fit-content; }
  .titular.abierto, .lista .titular { padding-left: 20px; }
  .lista .titular { position: static; padding-bottom: 16px; }
  h1 { font-size: clamp(28px, 3.5vw, 50px); line-height: 1.04; font-weight: 480; font-stretch: 100%; letter-spacing: -0.018em; max-width: 17em; text-wrap: balance; }
  h1:focus-visible { outline: none; }
  .cifra { font-weight: 780; font-stretch: 118%; white-space: nowrap; }
  h1.nivel { font-size: clamp(22px, 2.3vw, 32px); overflow-wrap: anywhere; max-width: 100%; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; overflow: hidden; }
  .lista h1 { font-size: clamp(24px, 2.5vw, 34px); max-width: none; }
  .detalle { margin-top: 10px; font-size: 17px; }
  .nota { margin-top: 10px; max-width: 40em; }
  .nota summary { cursor: pointer; text-decoration: underline; text-underline-offset: 3px; text-decoration-color: var(--linea-fuerte); width: fit-content; }
  details.nota { position: relative; }
  /* Flota sobre el mapa: abrirla no encoge los testigos. */
  .lugares { position: absolute; top: calc(100% + 6px); left: 0; z-index: 3; width: max-content; max-width: min(40em, 80vw); padding: 10px 16px 12px; background: var(--superficie); border: 1.5px solid var(--tinta); border-radius: 3px; }
  /* Lo que queda debajo no asoma a medias. */
  .titular:has(details.nota[open]) :is(.desglose, .acciones) { visibility: hidden; }
  .lugares ul { margin-top: 5px; }
  .nota li { overflow-wrap: anywhere; color: var(--tenue); }
  .otra { margin-right: 6px; }
  .desglose { display: flex; flex-wrap: wrap; gap: 6px 20px; margin-top: 18px; max-width: 620px; }
  .lista .desglose { max-width: none; }
  .desglose button { display: flex; align-items: center; gap: 9px; text-align: left; background: none; border: 0; border-bottom: 2px solid transparent; padding: 3px 2px 5px; }
  .desglose button:hover { border-color: var(--linea-fuerte); }
  .desglose button[aria-pressed='true'] { border-color: var(--tinta); }
  .valor { display: block; font-weight: 700; font-stretch: 88%; font-size: 16px; line-height: 1.1; }
  .que { font-size: 13px; line-height: 1.2; display: block; }
  .acciones { display: flex; flex-wrap: wrap; align-items: center; gap: 6px 18px; margin-top: 16px; }
  .acciones > :global(*) { white-space: nowrap; }
  .abierto .acciones { margin-top: 8px; }
  nav { display: flex; flex-wrap: wrap; align-items: center; gap: 0 8px; }
  nav .paso { max-width: 300px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  aside { width: 348px; flex: none; display: flex; flex-direction: column; min-height: 0; background: var(--superficie); border-left: 1.5px solid var(--tinta); z-index: 6; }
  .resumen { display: flex; justify-content: space-between; align-items: baseline; padding: 12px 18px; border: 0; border-top: 1.5px solid var(--tinta); background: var(--accion); color: var(--sobre-accion); }
  .suelto { position: absolute; right: 16px; bottom: 80px; z-index: 6; gap: 20px; border-radius: 3px; }
  .suelto.baja { bottom: 16px; }
  .resumen strong { font-size: 18px; font-stretch: 88%; }
  .suelta { margin-top: 14px; max-width: 620px; }
  .aviso { display: flex; flex-wrap: wrap; align-items: center; gap: 8px 20px; padding: 10px 20px; background: var(--superficie); border-bottom: 1.5px solid var(--tinta); }
  .aviso > div { flex: 1 1 420px; min-width: 0; overflow-wrap: anywhere; }
  .ejemplo { padding: 5px 20px; font-size: 13px; color: var(--tenue); border-top: 1px solid var(--linea); }
  @media (max-width: 1120px) {
    aside { position: absolute; inset: 0 0 0 auto; box-shadow: -14px 0 30px rgb(8 16 18 / 0.22); }
    .extra { display: none; }
    .barra { gap: 14px; }
    .mandos { gap: 4px; }
    .desglose { gap: 4px 14px; margin-top: 12px; }
    .titular { padding-top: 16px; }
  }
  @media (min-width: 2100px) and (min-height: 1100px) {
    h1 { font-size: 76px; }
    .desglose { max-width: 900px; }
    .valor { font-size: 22px; }
    .que { font-size: 16px; }
  }
  @media (forced-colors: active) {
    .secciones button { border: 0; padding-bottom: 7px; }
    .secciones button[aria-current] { outline: 3px solid Highlight; outline-offset: -3px; }
    .vistas button[aria-pressed='true'] { background: Highlight; color: HighlightText; forced-color-adjust: none; }
    .desglose button { border: 0; padding-bottom: 7px; }
    .desglose button[aria-pressed='true'] { outline: 3px solid Highlight; }
  }
  @media (max-height: 780px) {
    /* En poca altura, primero lo que ha pasado: el mapa no debe quedar aplastado. */
    .informa:not(.abierto) .desglose, .informa:not(.abierto) .acciones, .informa:not(.abierto) .nota { display: none; }
  }
  @media (max-height: 700px) {
    /* Con un aviso arriba queda poco sitio: el desglose está también en la lista. */
    .app:has(> :global(.aviso)) .mesa:not(.lista) .titular:not(.abierto) .desglose { display: none; }
    h1 { font-size: 28px; max-width: none; text-wrap: balance; }
    .acciones { margin-top: 10px; }
    .titular { padding-top: 12px; padding-bottom: 8px; }
  }
  @media (max-width: 760px), (max-height: 460px) {
    .app:has(> :global(.aviso)) .mesa:not(.lista) .titular:not(.abierto) .desglose { display: flex; }
    .app { height: auto; min-height: 100vh; }
    .barra { flex-wrap: wrap; gap: 5px 14px; padding: 6px 16px; }
    .barra .disco { order: 1; flex: 1 0 100%; }
    .barra span.disco { display: none; }
    .mandos { margin-left: auto; }
    main { overflow: visible; }
    .mesa { overflow: visible; }
    .titular, .titular.abierto, .lista .titular { position: static; padding: 14px 16px; }
    .marco { display: block; order: 1; position: relative; flex: none; height: 430px; overflow-x: auto; overflow-y: hidden; }
    .marco :global(.mapa) { right: auto; width: max(100%, 700px); }
    .acciones { flex-wrap: wrap; gap: 6px 18px; }
    /* Con todo en una columna hay sitio: no se pliega nada. */
    .informa:not(.abierto) .desglose { display: flex; }
    .informa:not(.abierto) .acciones { display: flex; }
    .informa:not(.abierto) .nota { display: block; }
    .desglose { max-width: none; }
    aside { position: fixed; inset: 0; width: auto; border: 0; z-index: 20; overflow-y: auto; }
    .suelto, .suelto.baja { position: fixed; bottom: 10px; }
    .aviso > div { flex-basis: 260px; }
  }
</style>
