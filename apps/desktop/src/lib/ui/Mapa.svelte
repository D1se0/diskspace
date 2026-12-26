<script lang="ts">
  import { tick, untrack } from 'svelte'
  import { app } from '../estado.svelte'
  import { edad, mostrable, numero, tamano } from '../formato'
  import { escenaAbierta, escenaSuperficie, HORIZONTES, type Escena, type Pieza, type Rect } from '../mapa/geometria'
  import { mineralDe } from '../mapa/minerales'
  import { leerPaleta, pintarPieza, type Paleta } from '../mapa/pintor'
  import { apariencia } from './apariencia.svelte'

  let { titular }: { titular: { x: number; alto: number } } = $props()

  let ancho = $state(0)
  let alto = $state(0)
  let lienzo = $state<HTMLCanvasElement>()
  let capaDom: HTMLElement
  let encima = $state<string | null>(null)
  let activa = $state<string | null>(null)
  let quieto = $state(true)

  /** Escala vigente: se conserva mientras las capas se asientan. */
  let escala = 0
  /** Al leer, los testigos crecen hacia un tercio de lo ocupado en ese volumen. */
  const piso = $derived(app.leyendo && app.ubicacion ? (app.ubicacion.total - app.ubicacion.libre) / 3 : 0)
  const escena = $derived.by((): Escena | null => {
    if (ancho < 50 || alto < 50) return null
    const m = { ancho, alto, titular }
    const primero = app.camino[0]
    if (!primero) {
      const e = escenaSuperficie(app.zonas, m, app.ahora, app.asentando && escala ? escala : undefined, piso)
      escala = e.escala
      return e
    }
    const z = app.zonas.find((z) => z.zona.id === primero.id || z.zona.id === primero.capa.padre)
    return z ? escenaAbierta(z, app.camino, app.camino.map((p) => p.contenido), m, app.ahora) : null
  })

  // Si el mapa cambia de tamaño, el puntero ya no señala lo mismo.
  $effect(() => {
    void [ancho, alto]
    encima = null
  })

  // --- Animación: cada pieza viaja desde donde está hasta su nuevo sitio. ---
  interface Viva { pieza: Pieza; de: Rect & { a: number }; a: Rect & { a: number }; ya: Rect & { a: number }; sale: boolean; salto: number }
  const vivas = new Map<string, Viva>()
  let inicio = 0
  let duracion = 0
  let peso = false
  let cuadro = 0
  let fondoAlfa = 1
  let paleta: Paleta | null = null
  const idPieza = (p: Pieza) => (p.fila < 0 ? 'n' : `f${p.fila}:`) + p.clave

  const suave = (t: number) => 1 - (1 - t) ** 3
  // Cae, llega con velocidad y se comprime apenas antes de quedar quieta.
  const caida = (t: number) => (t < 0.62 ? (t / 0.62) ** 2 : 1 - Math.sin(((t - 0.62) / 0.38) * Math.PI) * 0.035 * (1 - t))

  $effect(() => {
    const e = escena
    untrack(() => {
      if (!e) return
      // Al cerrarse la bandeja cambia el ancho: es parte del mismo asentamiento, no otro viaje.
      const enCurso = peso && !quieto && performance.now() - inicio < duracion
      const asentar = app.asentar || enCurso
      app.asentar = false
      const primera = vivas.size === 0
      const nuevas = new Set(e.piezas.map(idPieza))
      for (const p of e.piezas) {
        const k = idPieza(p)
        const destino = { x: p.x, y: p.y, w: p.w, h: p.h, a: 1 }
        const v = vivas.get(k)
        if (v) Object.assign(v, { pieza: p, de: { ...v.ya }, a: destino, sale: false })
        else {
          const o = p.origen
          const de = o ? { ...o, a: 0 } : asentar ? { ...destino, y: destino.y + destino.h, h: 0 } : { ...destino, a: 0 }
          // Las subcapas nacen repartidas dentro de la capa que se parte.
          if (o && p.eje === 'h') {
            const f = e.filas.at(-1)!
            const r = (p.x - f.x) / Math.max(1, f.w)
            Object.assign(de, { x: o.x + r * o.w, w: (p.w / Math.max(1, f.w)) * o.w })
          }
          vivas.set(k, { pieza: p, de, a: destino, ya: { ...de }, sale: false, salto: 0 })
        }
      }
      for (const [k, v] of vivas) if (!nuevas.has(k) && !(enCurso && v.sale)) {
        v.sale = true
        v.de = { ...v.ya }
        if (asentar && v.pieza.eje === 'v') {
          // El hueco se cierra sobre la primera capa que queda debajo.
          const debajo = e.piezas.filter((p) => p.padre === v.pieza.padre && (vivas.get(idPieza(p))?.de.y ?? 0) > v.ya.y)
          v.a = { ...v.ya, y: Math.min(e.base, ...debajo.map((p) => p.y)), h: 0 }
        } else v.a = { ...v.ya, a: 0 }
      }
      peso = asentar
      duracion = apariencia.reducido || primera ? 0 : asentar ? 900 : 420
      if (!enCurso) inicio = performance.now()
      fondoAlfa = duracion ? 0 : 1
      quieto = duracion === 0
      pedir()
    })
  })

  $effect(() => {
    apariencia.version
    apariencia.dpr
    app.tema
    app.seleccion
    app.filtro
    encima
    activa
    app.idioma
    paleta = null
    pedir()
  })

  $effect(() => {
    void app.camino
    const destino = app.regreso
    app.regreso = null
    if (destino) void tick().then(() => capaDom?.querySelector<HTMLElement>(`[data-id="${CSS.escape(destino)}"]`)?.focus({ focusVisible: false } as FocusOptions))
  })
  $effect(() => () => cancelAnimationFrame(cuadro))
  void document.fonts.ready.then(() => pedir())

  function pedir(): void {
    if (!cuadro) cuadro = requestAnimationFrame(pintar)
  }

  function pintar(ahora: number): void {
    cuadro = 0
    if (!lienzo || !escena) return
    const dpr = apariencia.dpr
    const [W, H] = [Math.round(ancho * dpr), Math.round(alto * dpr)]
    if (lienzo.width !== W || lienzo.height !== H) {
      lienzo.width = W
      lienzo.height = H
    }
    const g = lienzo.getContext('2d')!
    g.setTransform(dpr, 0, 0, dpr, 0, 0)
    g.clearRect(0, 0, ancho, alto)
    paleta ??= leerPaleta()
    const t = duracion ? Math.min(1, Math.max(0, (ahora - inicio) / duracion)) : 1
    const f = peso ? caida(t) : suave(t)
    fondoAlfa = Math.max(0, Math.min(1, (t - 0.45) / 0.55))
    let sigue = t < 1
    for (const [k, v] of vivas) {
      for (const c of ['x', 'y', 'w', 'h', 'a'] as const) v.ya[c] = v.de[c] + (v.a[c] - v.de[c]) * f
      v.ya.a = Math.max(0, Math.min(1, v.ya.a))
      if (t >= 1 && v.sale) vivas.delete(k)
      const meta = !apariencia.reducido && !v.sale && (k === encima || k === activa) ? 9 : 0
      if (Math.abs(meta - v.salto) > 0.2) {
        v.salto += (meta - v.salto) * 0.28
        sigue = true
      } else v.salto = meta
    }
    pintarFondo(g, escena, paleta)
    const orden = [...vivas.entries()].sort((a, b) => Number(a[0] === encima || a[0] === activa) - Number(b[0] === encima || b[0] === activa) || a[1].pieza.fila - b[1].pieza.fila || a[1].ya.y - b[1].ya.y || a[1].ya.x - b[1].ya.x)
    for (const [k, v] of orden) {
      const { capa } = v.pieza.tramo
      const q = v.pieza.eje === 'v' ? { ...v.ya, x: v.ya.x + v.salto } : { ...v.ya, y: v.ya.y + v.salto }
      g.globalAlpha = v.ya.a
      pintarPieza(g, q, {
        textura: capa ? capa.veredicto : 'sedimento', mineral: capa ? mineralDe(capa.categoria) : 'basalto', clave: v.pieza.clave, eje: v.pieza.eje,
        grieta: !!capa?.sinComprobar, hueco: !!capa && app.enBandeja(capa) !== null, tapa: false, fin: v.pieza.fin || v.salto > 1,
        atenuada: !!app.filtro && capa?.veredicto !== app.filtro, realce: k === encima || k === activa || v.pieza.abierta || (!!capa && app.fichaDe?.id === capa.id),
      }, paleta, dpr)
    }
    g.globalAlpha = 1
    if (sigue) pedir()
    else quieto = true
  }

  /** Suelo, líneas de igual edad y cintas entre niveles. */
  function pintarFondo(g: CanvasRenderingContext2D, e: Escena, p: Paleta): void {
    g.globalAlpha = fondoAlfa
    g.strokeStyle = p.tenue
    const superficie = e.filas.length === 0
    if (superficie) {
      HORIZONTES.forEach((_, i) => {
        g.beginPath()
        g.lineWidth = i === 0 ? 1.6 : 1
        g.setLineDash(i === 0 ? [] : [2, 4])
        g.globalAlpha = fondoAlfa * (i === 0 ? 0.9 : 0.75)
        e.testigos.forEach((c, j) => {
          const y = c.horizontes[i]!
          if (j === 0) g.moveTo(68, y)
          else {
            const previo = e.testigos[j - 1]!
            const [x0, y0] = [previo.x + previo.w, previo.horizontes[i]!]
            const m = (c.x - x0) * 0.45
            g.moveTo(x0, y0)
            g.bezierCurveTo(x0 + m, y0, c.x - m, y, c.x, y)
            return
          }
          g.lineTo(c.x, y)
        })
        g.stroke()
      })
      g.setLineDash([])
      g.globalAlpha = fondoAlfa
      g.strokeStyle = p.tinta
      g.lineWidth = 1.5
      g.beginPath()
      g.moveTo(0, e.base + 7)
      g.lineTo(ancho, e.base + 7)
      g.stroke()
    } else {
      const c = e.testigos[0]!
      g.setLineDash([2, 4])
      for (const y of c.horizontes) {
        g.beginPath()
        g.moveTo(68, y)
        g.lineTo(c.x, y)
        g.stroke()
      }
      g.setLineDash([])
      for (const f of e.filas) {
        const o = f.padre
        if (!o) continue
        g.beginPath()
        if (f.eje === 'v') {
          g.moveTo(o.x + o.w, o.y)
          g.bezierCurveTo(o.x + o.w + 30, o.y, f.x - 30, f.y, f.x, f.y)
          g.lineTo(f.x, f.y + f.h)
          g.bezierCurveTo(f.x - 30, f.y + f.h, o.x + o.w + 30, o.y + o.h, o.x + o.w, o.y + o.h)
        } else {
          g.moveTo(o.x, o.y + o.h)
          g.lineTo(f.x, f.y)
          g.lineTo(f.x + f.w, f.y)
          g.lineTo(o.x + o.w, o.y + o.h)
        }
        g.closePath()
        g.globalAlpha = fondoAlfa * 0.16
        g.fillStyle = p.tinta
        g.fill()
        g.globalAlpha = fondoAlfa * 0.6
        g.stroke()
      }
      const f = e.filas.at(-1)
      if (f) {
        g.globalAlpha = fondoAlfa
        g.setLineDash([2, 4])
        for (const x of f.horizontes) {
          if (x > f.x + f.w - 2) continue
          g.beginPath()
          g.moveTo(x, f.y + f.h + 9)
          g.lineTo(x, f.y + f.h + pieFila + 13)
          g.stroke()
        }
        g.setLineDash([])
      }
    }
    g.globalAlpha = 1
  }

  // --- Etiquetas ---
  const t = $derived(app.t)
  const nombreTramo = (p: Pieza) => (p.tramo.capa ? mostrable(app.nombre(p.tramo.capa.nombre)) : t.sedimento)
  function descripcion(p: Pieza): string {
    const c = p.tramo.capa
    const partes = [nombreTramo(p), tamano(p.tramo.bytes, app.idioma)]
    // El lector no ve la columna: la zona y su total van en el nombre.
    const z = p.fila < 0 ? escena?.testigos.find((x) => x.zona.id === p.padre)?.zona : undefined
    const zona = z ? [`${t.zonas[z.zona]}: ${tamano(z.enDisco, app.idioma)}`] : []
    if (!c) return [...partes, t.elementos(p.tramo.elementos, numero(p.tramo.elementos, app.idioma)), ...zona].join(', ')
    partes.push(edad(c.fecha, app.ahora, app.idioma), t.veredictos[c.veredicto])
    if (c.sinComprobar) partes.push(t.sinComprobar)
    if (app.enBandeja(c) !== null) partes.push(t.incluida)
    return [...partes, ...zona].join(', ')
  }

  /** Rótulos de la regla, separados para que no se pisen. */
  function separar(ys: number[], minimo: number, tope: number): number[] {
    const r = [...ys]
    for (let i = 1; i < r.length; i++) r[i] = Math.max(r[i]!, r[i - 1]! + minimo)
    const exceso = r.at(-1)! - tope
    if (exceso > 0) {
      r[r.length - 1] = tope
      for (let i = r.length - 2; i >= 0; i--) r[i] = Math.min(r[i]!, r[i + 1]! - minimo)
    }
    return r
  }
  const rotulos = $derived(escena?.testigos[0] ? separar(escena.testigos[0].horizontes, 19, escena.testigos[0].base + 2) : [])
  /** En la fila activa, las fechas que caen juntas se rotulan una vez. */
  const fechasFila = $derived.by(() => {
    const f = escena?.filas.at(-1)
    if (!f) return []
    const r: { x: number; texto: string }[] = []
    f.horizontes.forEach((x, i) => {
      const texto = t.horizontes[HORIZONTES[i]!]
      const previo = r.at(-1)
      if (x > f.x + f.w - 50) return
      if (previo && x - previo.x < 74) {
        // En el mismo punto manda la fecha más antigua: de ahí en adelante, todo lo es más.
        if (x - previo.x < 4) previo.texto = texto
        return
      }
      r.push({ x, texto })
    })
    return r
  })
  /** Alto del rótulo bajo la fila; la fecha va después, fuera del aro de foco. */
  const pieFila = $derived(ancho >= 2100 ? 78 : 62)
  const ultimaFila = $derived(escena?.filas.length ? app.camino.length - 1 : -1)
  const pasoTestigo = $derived(escena?.testigos[0]?.paso ?? 0)

  // --- Interacción ---
  async function abrir(p: Pieza): Promise<void> {
    const c = p.tramo.capa
    const nivel = p.fila + 1
    if (app.leyendo) return
    if (c && !c.hijos) {
      app.fichaDe = c
      return
    }
    if (p.abierta) return
    const contenedor = p.fila < 0 ? app.zonas.find((z) => z.zona.id === p.padre)!.zona : app.camino[p.fila]!.capa
    const base = p.fila < 0 ? 0 : app.camino[p.fila]!.desde
    // Miles de archivos sueltos se recorren mejor en la lista que partidos una y otra vez.
    const sueltos = !c && !(app.camino[p.fila]?.contenido ?? app.zonas.find((z) => z.zona.id === p.padre)!.contenido).mayores.some((h) => h.hijos)
    await (c ? app.abrir(c, 0, nivel) : app.abrir(contenedor, base + p.tramo.desde, nivel))
    if (sueltos) {
      app.vista = 'lista'
      return
    }
    await tick()
    capaDom.querySelector<HTMLElement>(`[data-fila="${nivel}"]`)?.focus()
  }

  function vecino(p: Pieza, tecla: string): Pieza | undefined {
    const e = escena!
    const mismas = e.piezas.filter((q) => q.fila === p.fila && (p.fila >= 0 || q.x === p.x))
    const i = mismas.indexOf(p)
    const largo = p.eje === 'v' ? ['ArrowUp', 'ArrowDown'] : ['ArrowLeft', 'ArrowRight']
    if (tecla === largo[0]) return mismas[i - 1]
    if (tecla === largo[1]) return mismas[i + 1]
    if (p.fila < 0 && e.testigos.length > 1) {
      const j = e.testigos.findIndex((c) => c.x === p.x) + (tecla === 'ArrowRight' ? 1 : -1)
      const col = e.testigos[j]
      if (!col) return
      const y = p.y + p.h / 2
      return e.piezas.filter((q) => q.x === col.x).sort((a, b) => Math.abs(a.y + a.h / 2 - y) - Math.abs(b.y + b.h / 2 - y))[0]
    }
    const paso = tecla === 'ArrowRight' || tecla === 'ArrowDown' ? 1 : -1
    const fila = e.piezas.filter((q) => q.fila === p.fila + paso)
    return fila.find((q) => q.abierta) ?? fila[0]
  }

  function tecla(ev: KeyboardEvent, p: Pieza): void {
    if (ev.ctrlKey || ev.metaKey || ev.altKey) return
    if (ev.key.startsWith('Arrow')) {
      ev.preventDefault()
      const v = vecino(p, ev.key)
      if (v) capaDom.querySelector<HTMLElement>(`[data-id="${CSS.escape(idPieza(v))}"]`)?.focus()
    } else if (ev.key === 'Enter') {
      ev.preventDefault()
      void abrir(p)
    } else if (ev.key === ' ') {
      ev.preventDefault()
      if (p.tramo.capa) app.alternar(p.tramo.capa)
    } else if (ev.key.toLowerCase() === 'i' && p.tramo.capa && !app.leyendo) app.fichaDe = p.tramo.capa
  }

  function pulsar(p: Pieza): void {
    if (app.leyendo) return
    if (p.tramo.capa) app.fichaDe = p.tramo.capa
    else void abrir(p)
  }

  /** Una sola parada de tabulación; dentro se avanza con las flechas. */
  const parada = $derived(escena?.piezas.find((p) => idPieza(p) === activa) ? activa : escena?.piezas[0] ? idPieza(escena.piezas[0]) : null)
  /** Con la ficha abierta, el globo repetiría lo mismo. */
  const fichada = $derived(app.fichaDe ? (escena?.piezas.filter((p) => p.tramo.capa?.id === app.fichaDe!.id).map(idPieza)[0] ?? null) : null)
  const globo = $derived(quieto && encima && encima !== fichada ? (escena?.piezas.find((p) => idPieza(p) === encima && !p.abierta) ?? null) : null)
</script>

<div class="mapa" bind:clientWidth={ancho} bind:clientHeight={alto}>
  <!-- El fondo recoge el puntero cuando la capa se desplaza debajo de él. -->
  <canvas bind:this={lienzo} onpointermove={() => (encima = null)} aria-hidden="true"></canvas>
  <div class={['capas', { quieto }]} bind:this={capaDom} role="tree" aria-multiselectable="true" aria-label={t.mapa}>
    {#if escena}
      {#each escena.piezas as p (idPieza(p))}
        {const c = $derived(p.tramo.capa)}
        {const k = $derived(idPieza(p))}
        {const superficie = $derived(p.fila < 0 && ultimaFila < 0)}
        {const rotulada = $derived(superficie ? p.h >= 30 && pasoTestigo - p.w >= 62 : p.fila >= 0 && p.fila === ultimaFila && p.w >= 74)}
        <button role="treeitem" aria-level={p.fila + 2} aria-expanded={!c || c.hijos ? p.abierta : undefined}
          class={['capa', p.eje, { rotulada }]} data-id={k} data-fila={p.fila} tabindex={k === parada ? 0 : -1}
          aria-label={descripcion(p)} aria-keyshortcuts="Enter Space I" aria-selected={!!c && app.enBandeja(c) !== null}
          style:left="{p.x}px" style:top="{p.y}px"
          style:width="{superficie && rotulada ? pasoTestigo - (pasoTestigo < 135 ? 4 : pasoTestigo < 220 ? 12 : 26) : p.w}px" style:height="{p.eje === 'h' && p.fila === ultimaFila ? p.h + pieFila : p.h}px"
          onpointermove={() => encima !== k && (encima = k)} onpointerleave={() => encima === k && (encima = null)}
          onfocus={() => (activa = k)} onblur={() => activa === k && (activa = null)}
          onclick={() => pulsar(p)} ondblclick={() => void abrir(p)} onkeydown={(ev) => tecla(ev, p)}>
          {#if rotulada}
            <span class={['rotulo', { corto: p.eje === 'v' && p.h < 50, largo: p.eje === 'v' && p.h >= 84 }]} style:left={p.eje === 'v' ? `${p.w + (pasoTestigo < 135 ? 6 : 10)}px` : '4px'} style:top={p.eje === 'h' ? `${p.h + 14}px` : undefined}>
              <span class="nombre"><bdi>{nombreTramo(p)}</bdi></span>
              <span class="peso voz">{tamano(p.tramo.bytes, app.idioma)}</span>
            </span>
          {/if}
        </button>
      {/each}
      {#each rotulos as y, i (i)}
        <span class="horizonte" style:top="{y}px" aria-hidden="true">{t.horizontes[HORIZONTES[i]!]}</span>
      {/each}
      {#each fechasFila as f (f.x)}
        <span class="horizonte fila" style:left="{f.x}px" style:top="{escena.filas.at(-1)!.y + escena.filas.at(-1)!.h + pieFila + 15}px" aria-hidden="true">{f.texto}</span>
      {/each}
      {#each escena.testigos as z (z.zona.id)}
        <div class="pie" aria-hidden="true" style:left="{z.x}px" style:top="{escena.base + 13}px" style:width="{z.paso - 8}px">
          <span class="total voz">{tamano(z.zona.enDisco, app.idioma)}</span>
          <span class="zona">{t.zonas[z.zona.zona]}</span>
        </div>
      {/each}
      {#if globo}
        {const c = $derived(globo.tramo.capa)}
        {const dentro = $derived(globo.eje === 'h')}
        {const derecha = $derived(!dentro && globo.x + globo.w + 290 > ancho)}
        <div class="globo" aria-hidden="true"
          style:left={derecha ? undefined : `${dentro ? Math.min(globo.x + 16, ancho - 290) : globo.x + globo.w + 18}px`} style:right={derecha ? `${ancho - globo.x + 12}px` : undefined}
          style:top="{Math.max(8, Math.min(alto - 118, globo.eje === 'v' ? globo.y + globo.h / 2 - 44 : globo.y + globo.h / 2 - 40))}px">
          <strong><bdi>{nombreTramo(globo)}</bdi></strong>
          <span>{tamano(globo.tramo.bytes, app.idioma)} · {c ? edad(c.fecha, app.ahora, app.idioma) : t.elementos(globo.tramo.elementos, numero(globo.tramo.elementos, app.idioma))}</span>
          {#if c}<span>{t.veredictos[c.veredicto]}</span>{/if}
        </div>
      {/if}
    {/if}
  </div>
</div>

<style>
  .mapa { container-type: inline-size; position: absolute; inset: 0; overflow: hidden; }
  canvas { position: absolute; inset: 0; width: 100%; height: 100%; }
  .capas { position: absolute; inset: 0; pointer-events: none; }
  .capa { pointer-events: auto; }
  .capa { position: absolute; padding: 0; border: 0; background: none; text-align: left; border-radius: 2px; }
  .capa:focus-visible { outline-offset: 1px; z-index: 2; }
  .capas:not(.quieto) .capa:focus-visible { outline-color: transparent; }
  .rotulo { position: absolute; display: flex; flex-direction: column; gap: 1px; line-height: 1.16; transition: opacity 120ms; }
  .v .rotulo { top: 50%; right: 0; transform: translateY(calc(-50% + 4px)); }
  .h .rotulo { right: 6px; }
  .nombre { font-family: var(--voz), var(--datos); font-stretch: 88%; font-size: 13.5px; overflow: hidden; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; overflow-wrap: anywhere; hyphens: auto; background: var(--fondo); width: fit-content; }
  .largo .nombre { -webkit-line-clamp: 4; line-clamp: 4; }
  .peso { font-size: 14px; font-weight: 640; font-stretch: 88%; background: var(--fondo); width: fit-content; white-space: nowrap; }
  @container (max-width: 1240px) { .v .nombre { font-size: 12.2px; font-stretch: 67%; } }
  @container (min-width: 2100px) {
    .nombre { font-size: 17px; }
    .peso, .corto .peso { font-size: 17px; }
    .total { font-size: 26px; }
    .zona, .horizonte { font-size: 16px; }
  }
  .corto .nombre { display: block; white-space: nowrap; text-overflow: ellipsis; max-width: 100%; }
  .corto .peso { line-height: 1; font-size: 13px; }
  .capas:not(.quieto) :is(.rotulo, .horizonte) { opacity: 0; transition: none; }
  .horizonte { position: absolute; left: 10px; font-size: 12.5px; color: var(--tenue); transform: translateY(-50%); white-space: nowrap; pointer-events: none; background: var(--fondo); padding-right: 4px; }
  .horizonte.fila { transform: translateX(4px); }
  .pie { position: absolute; display: flex; flex-direction: column; line-height: 1.2; pointer-events: none; }
  .total { font-size: 19px; font-weight: 700; font-stretch: 84%; white-space: nowrap; }
  .zona { font-size: 13.5px; overflow-wrap: anywhere; }
  .globo { position: absolute; z-index: 5; max-width: 270px; display: flex; flex-direction: column; padding: 10px 13px; background: var(--superficie); border: 1.5px solid var(--tinta); border-radius: 2px; font-size: 13.5px; pointer-events: none; }
  .globo strong { font-weight: 650; font-size: 14.5px; line-height: 1.25; overflow-wrap: anywhere; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 3; line-clamp: 3; overflow: hidden; }
</style>
