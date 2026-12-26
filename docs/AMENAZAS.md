# Modelo de amenazas

Activos: los archivos del usuario, sus secretos y la veracidad de lo que se le muestra.

| Amenaza | Defensa | Estado |
|---|---|---|
| Carrera entre comprobar y usar | Identidad y huella en el plan, nueva comprobación, carpetas abiertas sin seguir enlaces, y otra mirada tras mover: si lo han cambiado, se devuelve. En un borrado definitivo queda un instante entre mirar un archivo y quitarlo; Unix no ofrece nada mejor | Hecho y probado en Linux |
| Enlaces o junctions maliciosos | No seguirlos; resolver la ruta real antes de comprobar la protección | Hecho y probado en Linux; borrado sin verificar en Windows |
| Nombres hostiles | Texto, nunca HTML; controles y marcas bidireccionales visibles | Hecho y probado |
| Inyección de argumentos | Binario resuelto, argumentos separados, sin shell; `Command::new` prohibido fuera de `diskspace-clean` | Hecho: no se lanza ningún programa para limpiar |
| Abuso del proceso elevado | Auxiliar mínimo, operaciones tipadas y validación propia | Pendiente: aún no hay proceso elevado |
| Interfaz comprometida | 36 órdenes, cada una con su permiso. Las de limpieza reciben números de un plan, nunca rutas, y Rust repite todas las comprobaciones | Hecho |
| Contenido remoto | CSP `default-src 'none'`. `style-src` admite estilos en línea porque Svelte posiciona las capas así | Hecho |
| Cadena de suministro | Versiones bloqueadas, `cargo deny`, `cargo audit`, SBOM y procedencia en cada versión; acciones de publicación fijadas por su huella y sin caché | Hecho en local; el flujo de publicación está sin ejecutar |
| Actualización falsa o alterada | Firma propia obligatoria, comprobada antes de instalar; dirección y clave fijadas al compilar; solo https | Hecho y probado en Linux con un paquete manipulado |
| Repetir una actualización antigua ya firmada | La firma incluye la versión y tiene que coincidir con la anunciada; nunca se instala una igual o menor | Hecho; la repetición no tiene prueba propia |
| Actualizar a mitad de una limpieza | El mismo cerrojo para las dos cosas | Hecho y probado |
| Notas de versión hostiles | Se muestran como texto y se cortan a 4.000 caracteres | Hecho |
| Robo de la clave de firma | Fuera del repositorio, en un entorno con aprobación manual; el resultado es un borrador | Preparado; depende de quien publique |
| La app habla con alguien sin decirlo | Se recorre entera anotando sus conexiones | Hecho en Linux: ninguna sale del equipo |
| Código que borra fuera de su sitio | Clippy y script en CI | Hecho, con prueba negativa |
| Regla demasiado optimista | Una evidencia nunca mejora un veredicto; sin regla no hay «Listo»; lo ilegible queda protegido | Hecho, por propiedades |
| Repositorio o configuración trampa | Git y las referencias se leen como datos, con límite de tamaño; no se ejecuta nada | Hecho y probado |
| Cierre o corte de luz a mitad | Registro previo a cada paso y conciliación al abrir | Hecho. Cierres probados; corte de luz real, no |
| Disco desconectado a mitad | Queda pendiente; ni «borrado» ni «perdido» | Hecho y probado en Linux |
| Borrar la última copia de un archivo | El motor exige que quede otra y la compara byte a byte justo antes de mover y de vaciar | Hecho, por propiedades |
| Un informe revela nombres privados | Rutas y nombres propios ocultos por defecto; se guarda en local | Hecho y probado |
| Papelera preparada por otra persona en un disco compartido | Debe pertenecer a quien usa la app | Hecho |
