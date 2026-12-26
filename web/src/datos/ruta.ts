import type { Mineral } from './disco'

export type Etapa = 'publicar' | 'despues' | 'estudio' | 'descartado'
export const ETAPAS: Record<Etapa, { nombre: string; texto: string }> = {
  publicar: { nombre: 'Lo siguiente', texto: 'Lo que más falta hace ahora que la 0.1.0 está fuera.' },
  despues: { nombre: 'Después', texto: 'Comprobar y completar lo que hoy está escrito, pero no probado en el sitio real.' },
  estudio: { nombre: 'En estudio', texto: 'Ideas con sentido y sin compromiso.' },
  descartado: { nombre: 'Descartado por ahora', texto: 'Se evaluó y hoy no compensa.' },
}
export interface Mejora { titulo: string; texto: string; etapa: Etapa; mineral: Mineral; destacada?: boolean }
export const MEJORAS: Mejora[] = [
  { titulo: 'Pruebas automáticas en los tres sistemas', texto: 'Cada cambio se comprueba en Linux, Windows y macOS. Falta que las tres pasen siempre, también en máquinas lentas.', etapa: 'publicar', mineral: 'malaquita', destacada: true },
  { titulo: 'Actualizaciones con dirección real', texto: 'La actualización firmada funciona contra un servidor de pruebas. Falta guardar la clave de firma y apuntarla a las versiones publicadas. Hasta entonces, la app no avisa de versiones nuevas.', etapa: 'publicar', mineral: 'turquesa' },
  { titulo: 'Arrancar siempre en menos de 2 segundos', texto: 'En el equipo de pruebas tarda entre 1,4 y 4,7 s. Hay que encontrar la causa y medir en equipos reales.', etapa: 'publicar', mineral: 'azufre', destacada: true },
  { titulo: 'macOS de verdad', texto: 'El motor pasa sus pruebas en un emulador, pero nadie lo ha abierto en un Mac. Faltan la papelera, los procesos abiertos y un paquete firmado.', etapa: 'despues', mineral: 'amatista', destacada: true },
  { titulo: 'Firma reconocida por Windows y macOS', texto: 'Con certificados propios, el sistema dejará de avisar al instalar.', etapa: 'despues', mineral: 'basalto' },
  { titulo: 'NVDA y VoiceOver', texto: 'Con Orca ya se han recorrido el mapa, la ficha y la limpieza. Faltan los lectores de Windows y macOS.', etapa: 'despues', mineral: 'azurita', destacada: true },
  { titulo: 'Archivos en la nube', texto: 'Diskspace evita descargar lo que solo está en la nube. Falta comprobarlo con OneDrive e iCloud reales.', etapa: 'despues', mineral: 'turquesa' },
  { titulo: 'Equipos ARM', texto: 'Hay un instalador de Windows ARM64 sin ejecutar. En Linux ARM64 aún no hay paquetes.', etapa: 'despues', mineral: 'cobre' },
  { titulo: 'Más pistas sobre quién usa qué', texto: 'Consultar los paquetes RPM, las bibliotecas dinámicas y las tareas programadas de otros usuarios.', etapa: 'despues', mineral: 'malaquita' },
  { titulo: 'Desconectar un disco de verdad', texto: 'La recuperación se ha probado desmontando discos y cortando procesos. Falta tirar del cable USB en pleno trabajo.', etapa: 'despues', mineral: 'basalto' },
  { titulo: 'Lectura rápida de NTFS', texto: 'Leer directamente la tabla de archivos de Windows (MFT). Necesita un auxiliar con permisos que todavía no existe, y la lectura normal ya cumple los objetivos.', etapa: 'estudio', mineral: 'azurita', destacada: true },
  { titulo: 'Reconocer clones', texto: 'En APFS, Btrfs y ReFS dos copias pueden compartir espacio. Hoy se avisa de que la cifra es un máximo; la idea es calcularla.', etapa: 'estudio', mineral: 'amatista' },
  { titulo: 'Contar las instantáneas', texto: 'Hoy se avisa si el disco las admite. La idea es decir si hay alguna y cuánto retiene.', etapa: 'estudio', mineral: 'cobre' },
  { titulo: 'Pruebas con entradas hostiles', texto: 'Ampliar el fuzzing de las reglas y de las búsquedas con cargo-fuzz.', etapa: 'estudio', mineral: 'malaquita' },
  { titulo: 'Flatpak', texto: 'Su aislamiento oculta procesos y carpetas: Diskspace enseñaría menos y casi nada saldría como listo. Podría volver para analizar solo la carpeta personal.', etapa: 'descartado', mineral: 'basalto' },
]
export const FASES: { nombre: string; texto: string; mineral: Mineral; alto: number }[] = [
  { nombre: 'Publicación', texto: 'Paquetes para Linux y Windows, actualizaciones firmadas y documentos. Instalar, actualizar y desinstalar, probado en cuatro sistemas Linux limpios y en Windows 11.', mineral: 'azufre', alto: 128 },
  { nombre: 'Pulido', texto: 'Cuatro rondas de revisión visual, tamaño del texto hasta el 200 %, teclado completo y lector de pantalla Orca.', mineral: 'amatista', alto: 108 },
  { nombre: 'Producto completo', texto: 'Reunir espacio, búsqueda, duplicados, proyectos, comparación, ignorados, informe y sus órdenes de terminal.', mineral: 'azurita', alto: 150 },
  { nombre: 'Limpieza', texto: 'Plan, papelera, restauración, borrado definitivo e historial. Con cierres forzados y discos desmontados a propósito.', mineral: 'cobre', alto: 134 },
  { nombre: 'Inteligencia', texto: '84 reglas con su fuente comprobada, lista protegida y evidencias del sistema.', mineral: 'malaquita', alto: 124 },
  { nombre: 'Lectura del disco', texto: 'Recorrido con hasta 16 hilos y tamaños contrastados con las herramientas de cada sistema.', mineral: 'turquesa', alto: 104 },
  { nombre: 'Prototipo visual', texto: 'El mapa de capas, la ficha y la bandeja, con un millón de archivos simulados.', mineral: 'amatista', alto: 92 },
  { nombre: 'Cimientos', texto: 'El motor de veredictos, la barrera contra funciones destructivas y el modelo de amenazas.', mineral: 'basalto', alto: 120 },
]
