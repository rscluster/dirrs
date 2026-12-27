# Referencia de la API

La raíz del crate exporta los módulos `scan` y `render` y reexporta los
elementos más usados:

```rust
pub mod render;
pub mod scan;

pub use render::{
    Connectors, RenderOptions, SizeFormat, format_size, render_text, render_text_with,
};
pub use scan::{
    Entry, EntryKind, MAX_DEPTH, Metadata, Options, ScanError, SortBy, Stats, Tree, Truncation,
    VisitEntry, WalkSummary, scan, visit,
};
```

`TreeIter` es público en `dirrs::scan` (lo devuelve `Tree::iter`) y no se
reexporta en la raíz del crate.

## Elementos públicos

| Elemento | Firma | Descripción |
| --- | --- | --- |
| `scan` | `fn(&Path, &Options) -> io::Result<Tree>` | Escanea un directorio recursivamente en un árbol propio |
| `visit` | `fn(&Path, &Options, F) -> io::Result<WalkSummary>` | Entrega entradas en preorden a un callback en streaming |
| `Options` | struct | Configuración de `scan`/`visit`: filtros, límites, orden y manejo de enlaces |
| `SortBy` | enum | `Name`, `Size`, `Modified` |
| `Truncation` | enum | `Entries`, `Files`, `Depth`; `as_str()` |
| `Metadata` | struct | `len`, `readonly`, `modified`, `accessed`, `created` opcionales |
| `Stats` | struct | `files`, `directories`, `symlinks`, `bytes` opcional; `entries()`, `add()` |
| `ScanError` | struct | `path`, `kind`, `message`; `Display` y `Error` |
| `Tree` | struct | `root`, `entries`, `count`, `truncated`, `truncated_by`, `metadata`, `errors`; helpers e iteradores |
| `TreeIter` | struct | Iterador en preorden sobre las entradas listadas (`dirrs::scan::TreeIter`) |
| `Entry` | struct | `name`, `path`, `relative`, `kind`, `size`, `metadata`, `target`, `children`; helpers y `stats()` |
| `EntryKind` | enum | `Directory`, `File`, `Symlink`; `as_str()` |
| `VisitEntry` | struct | Entrada prestada entregada por `visit` |
| `WalkSummary` | struct | `count`, `stats`, `truncated`, `truncated_by`, `metadata`, `errors` |
| `render_text` | `fn(&Tree, Connectors) -> String` | Wrapper de compatibilidad de `render_text_with` |
| `render_text_with` | `fn(&Tree, &RenderOptions) -> String` | Dibuja un árbol con opciones de renderizado configurables |
| `RenderOptions` | struct | `connectors`, `root_label`, `show_root`, `show_sizes`, `size_format`, `dirs_first` |
| `SizeFormat` | enum | `Human`, `Bytes` |
| `format_size` | `fn(u64, SizeFormat) -> String` | Formatea una cantidad de bytes |
| `Connectors` | enum | `Unicode`, `Ascii` |
| `MAX_DEPTH` | `usize` | Límite de profundidad de recursión por defecto (`64`) |

## `scan`

```rust
pub fn scan(root: &Path, options: &Options) -> std::io::Result<Tree>;
```

`scan` devuelve error cuando `root` no existe, no es un directorio o no se
puede leer. Las entradas se ordenan en cada nivel de directorio según
`options.sort` (`SortBy::Name` ascendente por defecto), opcionalmente con
`options.dirs_first` agrupando directorios antes que archivos. Las entradas
ocultas (nombres que empiezan con `.` en cualquier sistema, más el atributo de
archivo oculto en Windows y la bandera `UF_HIDDEN` en macOS) se omiten salvo
que `options.hidden` sea verdadero; los nombres de directorio presentes en
`options.skip_dirs` se omiten.

`options.dirs_only` conserva solo directorios (archivos y enlaces se omiten).
`options.include_sizes` lee metadatos y completa `Entry::size` con bytes de
archivos y totales recursivos de archivos listados para directorios.
`options.include_metadata` completa `Entry::metadata` y `Tree::metadata` con
`Metadata` portable. `options.max_entries` limita cuántas entradas se listan
(`None` significa sin límite de entradas), `options.max_files` limita cuántas
entradas clasificadas como archivo se listan (`None` significa sin límite de
archivos) y `options.max_depth` limita la profundidad de las entradas, donde
las entradas de nivel superior tienen profundidad `1` (`None` significa sin
límite de profundidad; por defecto es `Some(MAX_DEPTH)`). Los directorios más
allá de `max_depth` no se recorren; cuando se omitirían entradas en esa
profundidad, se marca `Tree::truncated` y `Tree::truncated_by` registra
`Truncation::Depth`.

`options.include_extensions` y `options.exclude_extensions` filtran entradas
que no son directorios por extensión sin distinción de mayúsculas y con punto
inicial opcional. `options.include_names` conserva solo entradas que no son
directorios que coincidan y `options.exclude_names` omite archivos y enlaces
que coincidan mientras poda directorios que coinciden; ambas usan patrones
glob que soportan `*` y `?` comparados contra nombres de entrada.
`options.min_size` y `options.max_size` son límites inclusivos en bytes para
entradas de archivo; los directorios no se ven afectados y los enlaces no
seguidos se omiten cuando se fija alguno de los límites.

Los enlaces simbólicos no se siguen por defecto: producen entradas
`EntryKind::Symlink`, su `target` se completa con `read_link` cuando está
disponible y `children` queda vacío. En Windows, las uniones de directorio
(junctions) y los enlaces simbólicos se reportan igual sin descender a sus
destinos. Cuando `options.follow_symlinks` está habilitado, los enlaces se
clasifican según su destino (`Directory` o `File` cuando el destino se
resuelve), conservan su `target` y los enlaces de directorio tienen sus hijos
escaneados; los ciclos de directorios se detectan contra ancestros
canonicalizados y se registran como valores `ScanError` no fatales en lugar de
recursar. Los enlaces cuyo destino no se puede resolver permanecen como
`EntryKind::Symlink`. Los directorios hijos ilegibles, los fallos de metadatos
o lectura de destino de enlace y los ciclos de enlaces se recolectan en
`Tree::errors` como valores `ScanError`.

## `visit`

```rust
pub fn visit<F>(root: &Path, options: &Options, visitor: F) -> std::io::Result<WalkSummary>
where
    F: FnMut(&VisitEntry<'_>);
```

`visit` es el compañero de streaming de `scan`. Valida `root` de la misma
forma (`Err` para una raíz inexistente, que no es directorio o ilegible),
comparte filtrado, orden, límites, manejo de enlaces y recolección de errores
con `scan`, realiza solo lecturas del sistema de archivos y entrega cada
entrada listada a `visitor` en preorden sin construir un `Tree` propio.

```rust
use std::path::Path;

use dirrs::{Options, visit};

fn main() -> std::io::Result<()> {
    let summary = visit(Path::new("."), &Options::default(), |entry| {
        println!("{}{}", "  ".repeat(entry.depth.saturating_sub(1)), entry.name);
    })?;
    println!("{} entries, truncated: {}", summary.count, summary.truncated);
    Ok(())
}
```

Campos de `VisitEntry`:

```rust
pub struct VisitEntry<'a> {
    pub name: &'a str,
    pub path: &'a Path,
    pub relative: &'a str,
    pub kind: EntryKind,
    pub depth: usize,
    pub is_last: bool,
    pub ancestors_last: &'a [bool],
    pub size: Option<u64>,
    pub metadata: Option<&'a Metadata>,
    pub target: Option<&'a Path>,
}
```

- `depth` es la profundidad de la entrada; las entradas de nivel superior
  tienen profundidad `1`.
- `is_last` es verdadero cuando la entrada es el último hijo de su padre.
- `ancestors_last` contiene, para cada ancestro desde el más externo hasta el
  padre inmediato, si ese ancestro fue el último hijo de su propio padre.
- `size` lleva los bytes de archivo cuando `Options::include_sizes` está
  habilitado. Los totales recursivos de directorios no están disponibles en
  modo streaming.
- `metadata` se completa cuando `Options::include_metadata` está habilitado.
- `target` se completa para enlaces simbólicos cuando el destino se puede leer
  y se conserva cuando un enlace seguido se clasifica según su destino.

Campos de `WalkSummary`:

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WalkSummary {
    pub count: usize,
    pub stats: Stats,
    pub truncated: bool,
    pub truncated_by: Option<Truncation>,
    pub metadata: Option<Metadata>,
    pub errors: Vec<ScanError>,
}
```

`count` es la cantidad de entradas entregadas al visitor, `stats` cubre las
entradas entregadas, `truncated` / `truncated_by` reportan límites de
entradas, archivos o profundidad, `metadata` es el metadato de la raíz cuando
está habilitado y `errors` recolecta errores de recorrido no fatales.

## `Options`

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    pub hidden: bool,
    pub dirs_only: bool,
    pub include_sizes: bool,
    pub include_metadata: bool,
    pub max_entries: Option<usize>,
    pub max_files: Option<usize>,
    pub max_depth: Option<usize>,
    pub skip_dirs: Vec<String>,
    pub include_extensions: Vec<String>,
    pub exclude_extensions: Vec<String>,
    pub include_names: Vec<String>,
    pub exclude_names: Vec<String>,
    pub min_size: Option<u64>,
    pub max_size: Option<u64>,
    pub sort: SortBy,
    pub dirs_first: bool,
    pub follow_symlinks: bool,
}
```

`Options::default()` establece:

- `hidden: false`, `dirs_only: false`;
- `include_sizes: false`, `include_metadata: false`;
- `max_entries: None`, `max_files: None`, `max_depth: Some(MAX_DEPTH)`;
- `skip_dirs`, `include_extensions`, `exclude_extensions`, `include_names` y
  `exclude_names` vacíos;
- `min_size: None`, `max_size: None`;
- `sort: SortBy::Name`, `dirs_first: false`, `follow_symlinks: false`.

Detalles de filtros:

- `include_extensions` / `exclude_extensions` se aplican a entradas que no son
  directorios. La comparación no distingue mayúsculas de minúsculas y el punto
  inicial es opcional en los valores configurados. Un `include_extensions` no
  vacío rechaza entradas sin una extensión coincidente, incluidas las entradas
  sin extensión.
- `include_names` / `exclude_names` comparan contra nombres de entrada (no
  rutas completas) usando patrones glob donde `*` coincide con cualquier
  secuencia y `?` coincide con cualquier carácter individual.
  `include_names` se aplica a entradas que no son directorios cuando no está
  vacío; `exclude_names` omite archivos y enlaces que coinciden y poda
  directorios que coinciden.
- `min_size` / `max_size` son límites inclusivos en bytes de archivo. Se
  aplican a entradas `EntryKind::File`; los directorios no se ven afectados y
  los enlaces no seguidos se omiten cuando se fija alguno de los límites.
  `None` desactiva un límite.
- `max_files` cuenta entradas clasificadas como `EntryKind::File`;
  `max_entries` cuenta todas las entradas listadas; `max_depth` cuenta niveles
  de entrada con las entradas de nivel superior en profundidad `1`.
  `Some(0)` no lista entradas (o archivos) y marca truncado cuando se listarían
  entradas visibles.
- `follow_symlinks` está desactivado por defecto. Consultá `scan` para la
  clasificación y el comportamiento de ciclos cuando está habilitado.

## `SortBy` y `Truncation`

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SortBy {
    /// Ascending file name (the default).
    #[default]
    Name,
    /// Descending size; directories use their platform metadata size before
    /// any recursive total is computed.
    Size,
    /// Newest modification time first.
    Modified,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Truncation {
    /// `max_entries` was reached.
    Entries,
    /// `max_files` was reached.
    Files,
    /// `max_depth` was reached.
    Depth,
}

impl Truncation {
    pub fn as_str(self) -> &'static str;
}
```

`SortBy::Name` es el orden ascendente por nombre por defecto. `SortBy::Size`
ordena de forma descendente y usa el tamaño de metadatos de la plataforma de
cada entrada; para directorios es su tamaño de metadatos antes de calcular
cualquier total recursivo. `SortBy::Modified` ordena por fecha de modificación
más reciente primero. `Size` y `Modified` desempatan por nombre de archivo
ascendente.

`Truncation::as_str()` devuelve los identificadores estables en minúsculas
`"entries"`, `"files"` y `"depth"`. `Tree::truncated_by` y
`WalkSummary::truncated_by` registran el primer límite que causó el truncado.

## `Metadata` y `Stats`

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Metadata {
    pub len: u64,
    pub readonly: bool,
    pub modified: Option<SystemTime>,
    pub accessed: Option<SystemTime>,
    pub created: Option<SystemTime>,
}

impl Metadata {
    pub fn from_std(metadata: &std::fs::Metadata) -> Self;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stats {
    pub files: usize,
    pub directories: usize,
    pub symlinks: usize,
    pub bytes: Option<u64>,
}

impl Stats {
    pub fn entries(&self) -> usize;
    pub fn add(&mut self, other: Self);
}
```

`Metadata` contiene solo campos portables; `len` es la longitud cruda en bytes
del sistema operativo (para directorios es metadato de la plataforma, no un
total recursivo), `readonly` sale de `Permissions::readonly()` y los tres
timestamps son `None` cuando la plataforma o el sistema de archivos no los
ofrecen. `Stats::default()` empieza con `bytes: Some(0)`; `bytes` pasa a `None`
cuando no se colectaron tamaños o falta el tamaño de algún archivo incluido.
`Stats::add` acumula conteos y sumas de bytes verificadas.

## `Tree` y `Entry`

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tree {
    pub root: PathBuf,
    pub entries: Vec<Entry>,
    pub count: usize,
    pub truncated: bool,
    pub truncated_by: Option<Truncation>,
    pub metadata: Option<Metadata>,
    pub errors: Vec<ScanError>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub name: String,
    pub path: PathBuf,
    pub relative: String,
    pub kind: EntryKind,
    pub size: Option<u64>,
    pub metadata: Option<Metadata>,
    pub target: Option<PathBuf>,
    pub children: Vec<Entry>,
}
```

`name` y `relative` usan UTF-8 con pérdida (`to_string_lossy`). `relative` usa
separador `/` en todas las plataformas. `size` se completa cuando
`Options::include_sizes` está habilitado: bytes para archivos y total recursivo
de tamaños de archivos listados para directorios. Las entradas ocultas,
omitidas o filtradas (por ejemplo archivos con `dirs_only`) no contribuyen a
los tamaños ni a `Stats`. `metadata` se completa cuando
`Options::include_metadata` está habilitado. `target` se completa para enlaces
simbólicos cuando `read_link` tiene éxito y se conserva cuando un enlace
seguido se clasifica como directorio o archivo. `Tree::count` cuenta las
entradas listadas en todo el árbol y excluye la raíz. `Tree::truncated` es
verdadero cuando se omitieron entradas visibles por un límite de entradas,
archivos o profundidad; `Tree::truncated_by` guarda el primer motivo
`Truncation` o `None`. `Tree::max_depth()` informa la profundidad máxima de
anidamiento de entradas (las entradas de nivel superior tienen profundidad
`1`; los árboles vacíos tienen profundidad `0`).

Helpers de `Tree`:

- `is_empty()`, `stats()`, `max_depth()`;
- `iter() -> TreeIter<'_>` para recorrido en preorden de cada entrada listada;
- `IntoIterator for &Tree`, que produce `&Entry` en la misma secuencia de
  preorden;
- iteradores `files()`, `directories()` y `symlinks()` filtrados por tipo;
- `find(relative: &str) -> Option<&Entry>` busca una entrada por ruta relativa
  a la raíz usando separador `/`; normaliza barras invertidas a `/`, recorta el
  `./` inicial y las `/` circundantes, y devuelve `None` para una ruta vacía;
- `extension_counts() -> BTreeMap<String, usize>` cuenta archivos listados por
  extensión en minúsculas, omitiendo archivos sin extensión.

Helpers de `Entry`: `is_dir()`, `is_file()`, `is_symlink()`, `child_count()`,
`is_empty_dir()`, `stats()`, `total_size()`.

`TreeIter` es un iterador en preorden devuelto por `Tree::iter()`:

```rust
pub struct TreeIter<'a> { /* private fields */ }

impl<'a> Iterator for TreeIter<'a> {
    type Item = &'a Entry;
}
```

## `ScanError`

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScanError {
    pub path: PathBuf,
    pub kind: std::io::ErrorKind,
    pub message: String,
}
```

`ScanError` implementa `Display` (`<ruta>: <mensaje>`) y `std::error::Error`.
Los errores de directorios hijos ilegibles, metadatos de hijos fallidos,
lectura de destino de enlace fallida y ciclos de directorios reportados cuando
`Options::follow_symlinks` está habilitado (con `io::ErrorKind::Other` y
mensaje `symbolic link cycle detected`) se guardan en `Tree::errors` (o
`WalkSummary::errors`) en lugar de abortar el escaneo; los errores de la raíz
siguen devolviendo `Err` desde `scan` y `visit`.

## `render_text`, `render_text_with` y formateo

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Connectors {
    #[default]
    Unicode,
    Ascii,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SizeFormat {
    #[default]
    Human,
    Bytes,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderOptions {
    pub connectors: Connectors,
    pub root_label: Option<String>,
    pub show_root: bool,
    pub show_sizes: bool,
    pub size_format: SizeFormat,
    pub dirs_first: bool,
}

pub fn render_text(tree: &Tree, connectors: Connectors) -> String;
pub fn render_text_with(tree: &Tree, options: &RenderOptions) -> String;
pub fn format_size(bytes: u64, format: SizeFormat) -> String;
```

`RenderOptions::default()` usa `Connectors::Unicode`, `root_label: None`,
`show_root: true`, `show_sizes: true`, `size_format: SizeFormat::Human` y
`dirs_first: false`. `render_text(tree, connectors)` es un wrapper de
compatibilidad que llama a `render_text_with` con los conectores indicados y
los valores por defecto para el resto de los campos.

`render_text_with` imprime la línea de etiqueta raíz cuando `show_root` es
verdadero, usando `root_label` cuando se proporciona o `tree.root.display()`
en caso contrario, seguida de una línea por entrada con los conectores
elegidos. Los enlaces simbólicos agregan ` -> target`. Las entradas que tienen
un `size` agregan un tamaño formateado por `format_size` cuando `show_sizes` es
verdadero. `dirs_first` muestra directorios antes que archivos en cada nivel
preservando el orden existente del árbol dentro de cada grupo (agrupación
estable). Cuando `tree.truncated` es verdadero se agrega una línea final
`... truncated at N entries`, donde `N` es `tree.count`; `tree.truncated_by`
reporta el motivo subyacente. Cuando `show_root` es falso se omite la línea de
la raíz y no se emite un salto de línea inicial. Los renderizadores no
imprimen metadatos; quien llama lee `Entry::metadata` y `Tree::metadata`
directamente.

`format_size` formatea `bytes` con unidades binarias (`B`, `KiB`, `MiB`,
`GiB`, `TiB`) para `SizeFormat::Human`, o como bytes crudos con sufijo `B`
(`"<bytes> B"`) para `SizeFormat::Bytes`.

## Garantías y límites

- No se escriben archivos, no se ejecutan programas y no se accede a la red.
- `scan` y `visit` realizan solo lecturas del sistema de archivos, incluso
  cuando `Options::follow_symlinks` está habilitado (se leen destinos y
  metadatos de enlaces pero nunca se modifican).
- Solo se usa la biblioteca estándar de Rust con `#![forbid(unsafe_code)]`; el
  crate no tiene dependencias externas.
- `scan` y `visit` nunca entran en pánico con nombres de archivo inusuales:
  los nombres y destinos se convierten con pérdida.
- Los errores hijos no fatales se recolectan en `Tree::errors` /
  `WalkSummary::errors`; la raíz debe poder leerse. Los ciclos de directorios
  con `follow_symlinks` son errores no fatales en lugar de recursión infinita.
- La librería no lee el contenido de los archivos, no imprime metadatos ni
  serializa JSON por sí misma.
- `max_entries`, `max_files`, `max_depth` y los filtros acotan la salida;
  cuando un límite trunca un escaneo, `truncated` y `truncated_by` lo
  describen y los tamaños y `Stats` cubren solo las entradas listadas. En modo
  streaming los tamaños recursivos de directorios no están disponibles.
- El orden de las entradas es determinista: `SortBy::Name` ascendente por
  defecto y `dirs_first` preserva el orden seleccionado dentro de cada grupo.
