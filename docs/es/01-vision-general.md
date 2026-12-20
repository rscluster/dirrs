# Visión general

`dirrs` es una librería de Rust para escanear árboles de directorios y
renderizarlos como texto. Separa la colección del sistema de archivos (`scan`)
del modelo propio del árbol (`Tree`, `Entry`) y del renderizado
(`render_text`).

El crate es una librería `std` pura:

- No tiene dependencias externas.
- Realiza solo lecturas del sistema de archivos: no escribe, no ejecuta
  programas ni accede a la red.
- Prohíbe el código inseguro con `#![forbid(unsafe_code)]`.
- Nunca sigue enlaces simbólicos; los enlaces se reportan como
  `EntryKind::Symlink` con su destino cuando está disponible.

## Qué hace

- Escanea recursivamente un directorio en un `Tree` propio cuyas entradas se
  ordenan de forma determinista por nombre de archivo.
- Soporta entradas ocultas (nombres con punto, más el atributo oculto en
  Windows y la bandera `UF_HIDDEN` en macOS), modo solo directorios, tamaños de
  archivo y totales recursivos de directorios, metadatos portables, un máximo
  de entradas y nombres de directorios a omitir provistos por quien llama
  mediante `Options`.
- Guarda para cada entrada su nombre, ruta completa, ruta relativa a la raíz
  con separador `/`, tipo, tamaño opcional, metadatos portables opcionales,
  destino de enlace opcional e hijos de directorio.
- Expone `Stats` recursivos (`files`, `directories`, `symlinks`, `bytes`
  opcional), helpers de directorio, `Tree::max_depth()` y errores no fatales
  `ScanError` en `Tree::errors`.
- Marca el árbol como `truncated` cuando se omiten entradas visibles por el
  límite de entradas o por el límite interno de seguridad `MAX_DEPTH = 64`.
- Renderiza el árbol con conectores Unicode o ASCII y agrega un marcador de
  truncado cuando corresponde; los metadatos se devuelven como datos para que
  quien llama elija cómo imprimirlos o serializarlos.

## Principios de diseño

- **Solo lectura y acotado.** El escaneo lee entradas de directorio y metadatos
  opcionales del sistema de archivos; nunca lee contenido de archivos, escribe
  archivos ni sigue enlaces simbólicos. `max_entries` y `MAX_DEPTH` protegen a
  quien llama de salidas sin límite.
- **Determinista.** Las entradas se ordenan por nombre de archivo en cada nivel.
- **Modelo y presentación separados.** `scan` construye un modelo `Tree`
  propio; `render_text` produce texto sin tocar el sistema de archivos.
- **Cero dependencias.** La librería compila solo con la biblioteca estándar de
  Rust.

## Límites

- Los directorios hijos ilegibles y los fallos de metadatos o de lectura de
  enlaces se recolectan en `Tree::errors`; solo una raíz inaccesible o que no
  es directorio devuelve error.
- Los nombres de archivo y destinos de enlaces se exponen como cadenas UTF-8
  con pérdida (`to_string_lossy`).
- El `Entry::size` de un directorio es el total recursivo de tamaños de
  archivos contenidos cuando `Options::include_sizes` está habilitado; el
  `Metadata::len` crudo del directorio depende del sistema operativo y no es un
  total recursivo.
- `Entry::relative` usa siempre separador `/` independientemente de la
  plataforma.
- La librería no serializa JSON ni imprime metadatos; quien llama mapea el
  modelo público del árbol a su propio formato.

## Puntos de entrada

| Elemento | Propósito |
| --- | --- |
| `scan` | Escanea un directorio raíz en un `Tree` |
| `Options` | Entradas ocultas, solo directorios, tamaños, metadatos, límite de entradas y directorios omitidos |
| `Tree` | Ruta raíz, entradas de nivel superior, cantidad listada, truncado, metadatos de raíz y errores |
| `Entry` | Nombre, rutas, tipo, tamaño, metadatos, destino de enlace e hijos |
| `EntryKind` | `Directory`, `File` o `Symlink` con `as_str()` |
| `Metadata` | Longitud en bytes portable, bandera de solo lectura y timestamps opcionales |
| `Stats` | Conteos recursivos de archivos/directorios/enlaces y total de bytes opcional |
| `ScanError` | Ruta, tipo de error y mensaje no fatal |
| `render_text` | Dibuja un árbol con `Connectors::Unicode` o `Connectors::Ascii` |
| `MAX_DEPTH` | Límite interno de seguridad de profundidad (`64`) |

## Mapa de documentación

- [Instalación](02-instalacion.md): requisitos y cómo agregar la dependencia.
- [Uso](03-uso.md): ejemplos prácticos de escaneo y renderizado.
- [Referencia de la API](04-api.md): tipos, campos, funciones y errores.
- [Desarrollo](05-desarrollo.md): comprobaciones locales, estructura y CI.
