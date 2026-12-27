# Visión general

`dirrs` es una librería de Rust para escanear árboles de directorios y
renderizarlos como texto. Separa la colección del sistema de archivos (`scan`,
o el streaming con `visit`) del modelo propio del árbol (`Tree`, `Entry`) y del
renderizado (`render_text`, `render_text_with`).

El crate es una librería `std` pura:

- No tiene dependencias externas.
- Realiza solo lecturas del sistema de archivos: no escribe, no ejecuta
  programas ni accede a la red.
- Prohíbe el código inseguro con `#![forbid(unsafe_code)]`.
- Los enlaces simbólicos se reportan como `EntryKind::Symlink` con su destino
  cuando está disponible y no se siguen por defecto. Con
  `Options::follow_symlinks`, los enlaces se clasifican según su destino y los
  ciclos de directorios se reportan como valores `ScanError` no fatales.

## Qué hace

- Escanea recursivamente un directorio en un `Tree` propio cuyas entradas se
  ordenan de forma determinista en cada nivel según `Options::sort` (`Name`
  ascendente por defecto, `Size` descendente o `Modified` más reciente
  primero), con agrupación opcional `dirs_first`.
- Soporta entradas ocultas (nombres con punto, más el atributo oculto en
  Windows y la bandera `UF_HIDDEN` en macOS), modo solo directorios, tamaños de
  archivo y totales recursivos de directorios, metadatos portables, nombres de
  directorios a omitir, filtros de extensión y nombre glob (incluir/excluir),
  límites inclusivos de tamaño de archivo, límites (`max_entries`, `max_files`,
  `max_depth`) y seguimiento opcional de enlaces mediante `Options`.
- Transmite entradas sin construir un árbol mediante `visit`, entregando
  valores `VisitEntry` en preorden y devolviendo un `WalkSummary`; el filtrado,
  orden, límites, manejo de enlaces y recolección de errores coinciden con
  `scan`, mientras que los tamaños recursivos de directorios no están
  disponibles en modo streaming.
- Guarda para cada entrada su nombre, ruta completa, ruta relativa a la raíz
  con separador `/`, tipo, tamaño opcional, metadatos portables opcionales,
  destino de enlace opcional e hijos de directorio.
- Expone `Stats` recursivos (`files`, `directories`, `symlinks`, `bytes`
  opcional), helpers de directorio, `Tree::max_depth()`, helpers de recorrido y
  búsqueda de `Tree` (`iter`, `IntoIterator for &Tree`, `files`, `directories`,
  `symlinks`, `find`, `extension_counts`) y errores no fatales `ScanError`.
- Marca el árbol como `truncated` cuando se omiten entradas visibles y registra
  el primer motivo en `truncated_by` (`Truncation::{Entries, Files, Depth}`);
  `max_depth` por defecto es `Some(MAX_DEPTH)` (`64`) y `None` significa
  ilimitado.
- Renderiza el árbol con conectores Unicode o ASCII y opciones configurables
  (etiqueta de raíz, visibilidad de raíz/tamaños, `SizeFormat`, agrupación
  estable de directorios primero), agregando un marcador de truncado cuando
  corresponde; los metadatos se devuelven como datos para que quien llama elija
  cómo imprimirlos o serializarlos.

## Principios de diseño

- **Solo lectura y acotado.** El escaneo y el streaming leen entradas de
  directorio y metadatos opcionales del sistema de archivos; nunca leen
  contenido de archivos, escriben archivos ni usan la red. `max_entries`,
  `max_files`, `max_depth` (por defecto `Some(MAX_DEPTH)`), los filtros y el
  modo opcional `follow_symlinks` protegen a quien llama de salidas sin límite
  y de ciclos de directorios.
- **Determinista.** Las entradas se ordenan según el `SortBy` seleccionado
  (`Name` ascendente por defecto); `dirs_first` preserva el orden seleccionado
  dentro de cada grupo.
- **Modelo, streaming y presentación separados.** `scan` construye un modelo
  `Tree` propio, `visit` transmite entradas a un callback, y `render_text` /
  `render_text_with` producen texto sin tocar el sistema de archivos.
- **Cero dependencias.** La librería compila solo con la biblioteca estándar de
  Rust.

## Límites

- Los directorios hijos ilegibles, los fallos de metadatos o de lectura de
  enlaces y los ciclos de directorios con `follow_symlinks` se recolectan en
  `Tree::errors` (o `WalkSummary::errors`); solo una raíz inaccesible o que no
  es directorio devuelve error.
- Los nombres de archivo y destinos de enlaces se exponen como cadenas UTF-8
  con pérdida (`to_string_lossy`).
- El `Entry::size` de un directorio es el total recursivo de tamaños de
  archivos listados contenidos cuando `Options::include_sizes` está habilitado;
  el `Metadata::len` crudo del directorio depende del sistema operativo y no es
  un total recursivo, y el modo streaming no calcula tamaños recursivos de
  directorios.
- `Entry::relative` usa siempre separador `/` independientemente de la
  plataforma.
- Con `follow_symlinks`, un enlace seguido se clasifica según su destino y
  conserva su `target`; los ciclos de directorios no recursan.
- `max_entries`, `max_files`, `max_depth` y los filtros acotan el resultado; los
  tamaños y `Stats` tras un truncado cubren solo las entradas listadas.
- La librería no serializa JSON ni imprime metadatos; quien llama mapea el
  modelo público a su propio formato.

## Puntos de entrada

| Elemento | Propósito |
| --- | --- |
| `scan` | Escanea un directorio raíz en un `Tree` |
| `visit` | Transmite entradas en preorden a un callback y devuelve un `WalkSummary` |
| `Options` | Entradas ocultas, solo directorios, tamaños, metadatos, filtros, límites, orden y manejo de enlaces |
| `SortBy` | Orden por nivel `Name`, `Size` o `Modified` |
| `Truncation` | Motivo de corte anticipado: `Entries`, `Files` o `Depth`, con `as_str()` |
| `Tree` | Ruta raíz, entradas de nivel superior, cantidad listada, banderas de truncado, metadatos de raíz, errores y helpers |
| `Entry` | Nombre, rutas, tipo, tamaño, metadatos, destino de enlace e hijos |
| `EntryKind` | `Directory`, `File` o `Symlink` con `as_str()` |
| `VisitEntry` / `WalkSummary` | Entrada de callback de streaming y resumen del recorrido |
| `Metadata` | Longitud en bytes portable, bandera de solo lectura y timestamps opcionales |
| `Stats` | Conteos recursivos de archivos/directorios/enlaces y total de bytes opcional |
| `ScanError` | Ruta, tipo de error y mensaje no fatal |
| `render_text` | Wrapper de compatibilidad que dibuja un árbol con `Connectors` |
| `render_text_with` | Dibuja un árbol con `RenderOptions` |
| `RenderOptions` / `SizeFormat` | Conectores, etiqueta de raíz, visibilidad de raíz/tamaños, formato de tamaño y `dirs_first` |
| `format_size` | Formatea bytes como unidades binarias legibles o bytes crudos |
| `Connectors` | Conectores `Unicode` o `Ascii` |
| `MAX_DEPTH` | Límite de profundidad de recursión por defecto (`64`) |

## Mapa de documentación

- [Instalación](02-instalacion.md): requisitos y cómo agregar la dependencia.
- [Uso](03-uso.md): ejemplos prácticos de escaneo, streaming y renderizado.
- [Referencia de la API](04-api.md): tipos, campos, funciones y errores.
- [Desarrollo](05-desarrollo.md): comprobaciones locales, estructura y CI.
