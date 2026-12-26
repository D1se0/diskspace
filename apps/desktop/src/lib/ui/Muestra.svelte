<script lang="ts">
  // Fragmento de roca con la misma textura y semilla que en el mapa.
  import { mineralDe, type Mineral } from '../mapa/minerales'
  import { leerPaleta, pintarPieza, type Textura } from '../mapa/pintor'
  import type { Categoria } from '../contrato/Categoria'
  import { apariencia } from './apariencia.svelte'

  let { textura, categoria, mineral, clave, ancho, alto, grieta = false }: {
    textura: Textura; categoria?: Categoria; mineral?: Mineral; clave: string; ancho: number; alto: number; grieta?: boolean
  } = $props()
  let lienzo: HTMLCanvasElement

  $effect(() => {
    apariencia.version
    const dpr = apariencia.dpr
    lienzo.width = ancho * dpr
    lienzo.height = alto * dpr
    const g = lienzo.getContext('2d')!
    g.scale(dpr, dpr)
    const eje = ancho > alto * 1.4 ? 'h' : 'v'
    const caja = eje === 'v' ? { x: 1, y: 1, w: ancho - 2, h: alto - 9 } : { x: 1, y: 1, w: ancho - 11, h: alto - 2 }
    pintarPieza(g, caja, { textura, mineral: mineral ?? mineralDe(categoria ?? 'desconocido'), clave, eje, grieta, hueco: false, tapa: true, fin: true, atenuada: false, realce: false }, leerPaleta(), dpr)
  })
</script>

<canvas bind:this={lienzo} style:width="{ancho}px" style:height="{alto}px" aria-hidden="true"></canvas>

<style>
  canvas { display: block; flex: none; }
</style>
