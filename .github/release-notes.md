## Novedades

- Arreglada la conexión en equipos donde fallaba por un certificado no reconocido (por ejemplo, algunas VDI o redes de empresa).
- Aplicación rehecha: ocupa unos 7 MB (antes 93), arranca en menos de un segundo y gasta mucha menos memoria.
- Aspecto nuevo, instalador opcional y arranque con Windows.
- Interruptor para activar o desactivar la sincronización, en la ventana y en el menú de la bandeja. Se recuerda al reiniciar.
- Pausa desde la bandeja (15 minutos o 1 hora): lo que copies mientras tanto no se comparte.
- Cifrado opcional del contenido con una contraseña. Todos los equipos necesitan la versión 2.0.0 o superior y la misma contraseña.
- Historial con los últimos 20 textos sincronizados, para volver a copiar uno con un clic. Solo está en memoria: se borra al cerrar la aplicación.
- Lo que copias se sube al instante, sin comprobar el portapapeles cada segundo.
- Después de suspender o bloquear el equipo, o si otra aplicación tiene ocupado el portapapeles, se reintenta y no se pierde lo copiado.
- Volver a copiar un texto que ya habías copiado antes se sincroniza de nuevo.
- Los errores que ocurren sin conexión se envían al recuperarla.

## Qué descargar

| Quieres… | Descarga |
|---|---|
| **Instalarla** (recomendado): menú Inicio y desinstalador | `ClipboardSync-setup.exe` |
| Usarla **sin instalar**, desde una carpeta o un USB | `ClipboardSync.exe` |

Si tu red no deja descargar ficheros `.exe` ni `.zip`:

1. Descarga el `.custom` equivalente: `ClipboardSync-setup.custom` o `ClipboardSync.custom`.
2. Cámbiale la extensión a `.zip`.
3. Descomprímelo y usa el `.exe` que contiene.

Las versiones ya instaladas se actualizan solas: avisan en la ventana y piden confirmación.

Los ficheros `update.json` y `latest.yml` los usa la propia aplicación para actualizarse. No hace falta descargarlos.
