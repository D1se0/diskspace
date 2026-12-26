<script lang="ts">
  import type { Proyecto } from '../contrato/Proyecto'
  import { app, seleccionable } from '../estado.svelte'
  import { edad, mostrable, numero, tamano } from '../formato'
  import Hoja from './Hoja.svelte'
  import Muestra from './Muestra.svelte'

  const t = $derived(app.t)
  const l = $derived(app.t.proyectos)
  let v = $state.raw<Proyecto[] | null>(null)
  let orden = $state<'peso' | 'edad' | 'nombre'>('peso')
  $effect(() => {
    const mia = app.version
    void app.fuente.proyectos().then((x) => mia === app.version && (v = x))
  })
  const peso = (p: Proyecto) => p.artefactos.reduce((s, a) => s + a.capa.enDisco, 0)
  const lista = $derived((v ?? []).toSorted((a, b) => (orden === 'peso' ? peso(b) - peso(a) : orden === 'edad' ? a.fecha - b.fecha : a.nombre.localeCompare(b.nombre)) || a.id - b.id))
  const b = (n: number) => tamano(n, app.idioma)
  function git(p: Proyecto): string {
    if (!p.git) return l.sinGit
    const { cambios: c, subido: s } = p.git
    return `${c === null ? l.cambiosNo : c ? l.cambios(c, numero(c, app.idioma)) : l.limpio} ${s === null ? l.subidoNo : s ? l.subido : l.sinSubir}`
  }
</script>

{#snippet acciones()}
  <label>{l.ordenar} <select bind:value={orden}>{#each ['peso', 'edad', 'nombre'] as const as o (o)}<option value={o}>{l.orden[o]}</option>{/each}</select></label>
{/snippet}

<Hoja titulo={l.titulo} entrada={l.entrada} acciones={lista.length ? acciones : undefined}>
  {#if !v}<p class="nada" role="status">{l.leyendo}</p>
  {:else if !v.length}<p class="nada">{l.nada}</p>
  {:else}<ul class="filas">
    {#each lista as p (p.id)}
      <li>
        <div class="proyecto">
          <h2><bdi>{mostrable(p.nombre)}</bdi></h2>
          <p class="tenue"><bdi>{mostrable(p.ruta)}</bdi></p>
          <p>{git(p)}</p>
          <p class="tenue">{l.cambio(edad(p.fecha, app.ahora, app.idioma))} · {l.propio(b(p.propio))}</p>
        </div>
        <div class="artefactos">
          {#each p.artefactos as a (a.capa.id)}
            {const dentro = $derived(app.enBandeja(a.capa) !== null)}
            <div class="artefacto">
              <Muestra textura={a.capa.veredicto} categoria={a.capa.categoria} clave="c{a.capa.id}" ancho={26} alto={36} grieta={a.capa.sinComprobar} />
              <div>
                <button class="nombre ver" title={t.verFicha} onclick={() => (app.fichaDe = a.capa)}><bdi>{mostrable(a.lugar)}</bdi></button>
                <p>{t.veredictos[a.capa.veredicto]}. {app.nombre(a.recuperar)}</p>
              </div>
              <p class="peso voz">{b(a.capa.enDisco)}</p>
              {#if seleccionable(a.capa)}<button class="enlace" aria-label="{dentro ? t.quitar : t.seleccionar}: {mostrable(p.nombre)}/{mostrable(a.lugar)}" onclick={() => app.alternar(a.capa)}>{dentro ? t.quitar : t.seleccionar}</button>{/if}
            </div>
          {:else}<p class="tenue">{l.sinArtefactos}</p>{/each}
        </div>
      </li>
    {/each}
  </ul>{/if}
</Hoja>

<style>
  select { background: var(--fondo); font-weight: 600; border: 0; border-bottom: 1.5px solid var(--linea-fuerte); min-height: 34px; padding: 4px; }
  li { display: grid; grid-template-columns: minmax(220px, 5fr) minmax(0, 7fr); gap: 8px 32px; padding: 14px 0; }
  .proyecto p { font-size: 14.5px; }
  .proyecto h2 { overflow-wrap: anywhere; }
  .artefactos { display: grid; gap: 10px; align-content: start; }
  .artefacto { display: grid; grid-template-columns: 26px minmax(0, 1fr) auto; gap: 0 13px; align-items: start; }
  .artefacto p { font-size: 14px; }
  .artefacto .peso { font-size: 17px; }
  .artefacto > .enlace { grid-column: 2; justify-self: start; padding: 2px 0; }
  .ver { background: none; border: 0; padding: 0; text-align: left; }
  .ver:hover { text-decoration: underline; }
  @media (max-width: 1120px) { li { grid-template-columns: minmax(0, 1fr); } }
</style>
