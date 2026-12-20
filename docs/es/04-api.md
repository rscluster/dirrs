# Referencia de la API

La raíz del crate exporta los módulos `scan` y `render` y reexporta los
elementos más usados:

```rust
pub mod render;
pub mod scan;

pub use render::{Connectors, render_text};
pub use scan::{
    Entry, EntryKind, MAX_DEPTH, Metadata, Options, ScanError, Stats, Tree, scan,
};
```

## Elementos públicos

| Elemento | Firma | Descripción |
| --- | --- | --- |
| `scan` | `fn(&Path, &Options) -> io::Result<Tree>` | Escanea un directorio recursivamente |
| `Options` | struct | `hidden`, `dirs_only`, `include_sizes`, `include_metadata`, `max_entries`, `skip_dirs` |
| `Metadata` | struct | `len`, `readonly`, `modified`, `accessed`, `created` opcionales |
| `Stats` | struct | `files`, `directories`, `symlinks`, `bytes` opcional; `entries()`, `add()` |
| `ScanError` | struct | `path`, `kind`, `message`; `Display` y `Error` |
| `Tree` | struct | `root`, `entries`, `count`, `truncated`, `metadata`, `errors`; `stats()`, `max_depth()`, `is_empty()` |
| `Entry` | struct | `name`, `path`, `relative`, `kind`, `size`, `metadata`, `target`, `children`; helpers y `stats()` |
| `EntryKind` | enum | `Directory`, `File`, `Symlink`; `as_str()` |
| `render_text` | `fn(&Tree, Connectors) -> String` | Dibuja un árbol como texto |
| `Connectors` | enum | `Unicode`, `Ascii` |
| `MAX_DEPTH` | `usize` | Límite interno de seguridad de recursión (`64`) |

## `scan`

```rust
pub fn scan(root: &Path, options: &Options) -> std::io::Result<Tree>;
```

`scan` devuelve error cuando `root` no existe, no es un directorio o no se
puede leer. Las entradas hijas se ordenan por nombre de archivo con orden de
`OsString`. Las entradas ocultas (nombres que empiezan con `.` en cualquier sistema y, en
Windows, el atributo de archivo oculto) se omiten salvo que `options.hidden`
sea verdadero; los nombres de directorio presentes en `options.skip_dirs` se
omiten. `options.dirs_only` conserva solo directorios (archivos y enlaces se
omiten). `options.include_sizes` lee metadatos y completa `Entry::size` con
bytes de archivos y totales recursivos para directorios.
`options.include_metadata` completa `Entry::metadata` y `Tree::metadata` con
`Metadata` portable. `options.max_entries` limita cuántas entradas se listan
(`None` significa sin límite de entradas).

Los enlaces simbólicos no se siguen: producen entradas `EntryKind::Symlink`, su
`target` se completa con `read_link` cuando está disponible y `children` queda
vacío. En Windows, las uniones de directorio (junctions) y los enlaces
simbólicos se reportan igual sin descender a sus destinos. Los directorios más allá de `MAX_DEPTH` niveles y los directorios hijos
ilegibles no producen hijos; el truncado por profundidad marca
`Tree::truncated`. Los errores no fatales (directorios hijos ilegibles,
metadatos de hijos fallidos o lectura de destino de enlace fallida) se
recolectan en `Tree::errors` como valores `ScanError`.

## `Options`

```rust
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Options {
    pub hidden: bool,
    pub dirs_only: bool,
    pub include_sizes: bool,
    pub include_metadata: bool,
    pub max_entries: Option<usize>,
    pub skip_dirs: Vec<String>,
}
```

El valor por defecto es sin entradas ocultas, archivos y directorios, sin
tamaños, sin metadatos, sin límite de entradas y sin nombres de directorios
omitidos.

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
los tamaños ni a `Stats`. `metadata` se completa
cuando `Options::include_metadata` está habilitado. `target` se completa para
enlaces simbólicos cuando `read_link` tiene éxito. `Tree::count` cuenta las
entradas listadas en todo el árbol y excluye la raíz.

Helpers: `Tree::is_empty()`, `Tree::stats()`, `Tree::max_depth()`;
`Entry::is_dir()`, `Entry::is_file()`, `Entry::is_symlink()`,
`Entry::child_count()`, `Entry::is_empty_dir()`, `Entry::stats()`,
`Entry::total_size()`.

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
Los errores de directorios hijos ilegibles, metadatos de hijos fallidos y
lectura de destino de enlace fallida se guardan en `Tree::errors` en lugar de
abortar el escaneo; los errores de la raíz siguen devolviendo `Err` desde
`scan`.

## `render_text`

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Connectors {
    #[default]
    Unicode,
    Ascii,
}

pub fn render_text(tree: &Tree, connectors: Connectors) -> String;
```

La salida empieza con `tree.root.display()` seguida de una línea por entrada.
Los hijos de un directorio se indentan con el conjunto de conectores elegido;
los enlaces simbólicos agregan ` -> target`; las entradas con `size` (archivos
y, con `include_sizes`, totales recursivos de directorios) agregan un tamaño
legible en bytes, KiB, MiB, GiB o TiB. Cuando `tree.truncated` es verdadero se
agrega una línea final `... truncated at N entries`. Los metadatos no los
imprime `render_text`; quien llama lee `Entry::metadata` y `Tree::metadata`
directamente.

## Garantías y límites

- No se escriben archivos, no se ejecutan programas y no se accede a la red.
- Solo se usa la biblioteca estándar de Rust con `#![forbid(unsafe_code)]`.
- `scan` nunca entra en pánico con nombres de archivo inusuales: los nombres y
  destinos se convierten con pérdida.
- Los errores hijos no fatales se recolectan en `Tree::errors`; la raíz debe
  poder leerse.
- La librería no lee el contenido de los archivos, no imprime metadatos ni
  serializa JSON por sí misma.
- Cuando `max_entries` o `MAX_DEPTH` truncan un escaneo, los tamaños y `Stats`
  cubren solo las entradas listadas.
