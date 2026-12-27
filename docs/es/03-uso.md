# Uso

## Escanear e imprimir un directorio

```rust
use std::path::Path;

use dirrs::{Connectors, Options, render_text, scan};

fn main() -> std::io::Result<()> {
    let tree = scan(Path::new("src"), &Options::default())?;
    println!("{}", render_text(&tree, Connectors::Unicode));
    Ok(())
}
```

`scan` ordena las entradas por nombre de archivo en cada nivel por defecto,
omite las entradas ocultas por defecto y aplica la `max_depth` por defecto de
`MAX_DEPTH` (`64`). `render_text` imprime la ruta raíz seguida de una línea
por entrada:

```text
src
├── lib.rs
└── scan.rs
```

## Opciones

```rust
use std::path::Path;

use dirrs::{Connectors, Options, SortBy, render_text, scan};

fn main() -> std::io::Result<()> {
    let options = Options {
        hidden: true,
        dirs_only: false,
        include_sizes: true,
        include_metadata: true,
        max_entries: Some(500),
        max_files: Some(200),
        max_depth: Some(8),
        skip_dirs: vec!["target".to_string(), "node_modules".to_string()],
        include_extensions: vec!["rs".to_string(), ".toml".to_string()],
        exclude_extensions: vec!["lock".to_string()],
        include_names: Vec::new(),
        exclude_names: vec!["*.tmp".to_string()],
        min_size: Some(1),
        max_size: Some(1_048_576),
        sort: SortBy::Size,
        dirs_first: true,
        follow_symlinks: false,
    };
    let tree = scan(Path::new("."), &options)?;
    println!(
        "{} entries, truncated: {} ({:?})",
        tree.count, tree.truncated, tree.truncated_by
    );
    println!("{}", render_text(&tree, Connectors::Ascii));
    let stats = tree.stats();
    println!(
        "{} files, {} directories, {} symlinks, bytes: {:?}",
        stats.files, stats.directories, stats.symlinks, stats.bytes
    );
    Ok(())
}
```

- `hidden` incluye nombres que empiezan con `.` y, en Windows, entradas
  marcadas con el atributo de oculto del sistema de archivos y, en macOS,
  entradas con la bandera `UF_HIDDEN`.
- `dirs_only` lista solo directorios; archivos y enlaces se omiten.
- `include_sizes` completa `Entry::size` con bytes de archivos y totales
  recursivos de archivos listados para directorios.
- `include_metadata` completa `Entry::metadata` y `Tree::metadata` con
  `Metadata` portable (`len`, `readonly`, timestamps opcionales). Los metadatos
  se devuelven como datos; la librería no los imprime.
- `max_entries` limita las entradas listadas (`None` significa sin límite);
  `Some(0)` no lista entradas y marca `truncated` si existen entradas visibles.
- `max_files` limita los archivos regulares/seguidos listados (`None` significa
  sin límite).
- `max_depth` limita la profundidad de las entradas, donde las entradas de
  nivel superior tienen profundidad `1` (`None` significa sin límite de
  profundidad). Por defecto es `Some(MAX_DEPTH)` (`Some(64)`).
- `skip_dirs` omite directorios cuyos nombres coincidan con una entrada; la
  coincidencia aplica a nombres de directorio en cualquier nivel.
- `include_extensions` conserva solo entradas que no son directorios cuya
  extensión coincida con uno de los valores listados; la coincidencia no
  distingue mayúsculas de minúsculas y el punto inicial es opcional. Una lista
  vacía desactiva el filtro.
- `exclude_extensions` omite entradas que no son directorios cuya extensión
  coincida con uno de los valores listados, con la misma coincidencia sin
  distinción de mayúsculas y punto inicial opcional.
- `include_names` conserva solo entradas que no son directorios cuyos nombres
  coincidan con al menos un patrón glob cuando la lista no está vacía. Los
  patrones soportan `*` y `?` y se comparan contra nombres de entrada.
- `exclude_names` omite archivos y enlaces cuyos nombres coincidan con algún
  patrón y poda los directorios que coinciden; los patrones soportan `*` y `?`
  y se comparan contra nombres de entrada.
- `min_size` y `max_size` son límites inclusivos en bytes para entradas
  `EntryKind::File`. Los directorios no se ven afectados; cuando se fija
  alguno de los límites, los enlaces no seguidos se omiten. `None` desactiva
  el límite.
- `sort` elige `SortBy::Name` (ascendente, por defecto), `SortBy::Size`
  (descendente) o `SortBy::Modified` (más reciente primero). El orden `Size`
  usa el tamaño de metadatos de la plataforma para directorios antes de
  calcular totales recursivos; `Size` y `Modified` desempatan por nombre de
  archivo ascendente.
- `dirs_first` ubica los directorios antes que los archivos en cada nivel,
  preservando el orden seleccionado dentro de cada grupo.
- `follow_symlinks` está desactivado por defecto. Cuando está apagado, los
  enlaces simbólicos se reportan como `EntryKind::Symlink` con su destino y no
  se expanden. Cuando está activado, los enlaces se clasifican según su
  destino (directorio o archivo), conservan `target` y los ciclos de
  directorios se reportan como errores no fatales `ScanError` en lugar de
  recursar. En Windows, las uniones de directorio (junctions) se reportan como
  enlaces cuando no se siguen.

Cuando un límite omite entradas visibles, `Tree::truncated` es verdadero y
`Tree::truncated_by` registra el primer motivo como `Truncation::{Entries,
Files, Depth}` (con valores en minúsculas de `as_str()`: `"entries"`,
`"files"` y `"depth"`).

## Trabajar con el modelo

`Tree` guarda la ruta raíz, las `entries` de nivel superior, el `count` total
listado, la bandera `truncated` y el `truncated_by` opcional, los `metadata`
opcionales de la raíz y los `errors` no fatales. Cada `Entry` tiene:

- `name`, `path` completa y `relative` con separador `/`;
- `kind` como `EntryKind::{Directory, File, Symlink}`;
- `size` opcional (bytes de archivo o total recursivo de directorio) y
  `metadata` opcional;
- `target` opcional para enlaces, conservado cuando un enlace seguido se
  clasifica según su destino;
- `children` para directorios.

```rust
use std::path::Path;

use dirrs::{Options, scan};

fn main() -> std::io::Result<()> {
    let tree = scan(
        Path::new("."),
        &Options {
            include_sizes: true,
            include_metadata: true,
            ..Options::default()
        },
    )?;
    let stats = tree.stats();
    println!("depth {}: {} files", tree.max_depth(), stats.files);
    for entry in &tree.entries {
        if entry.is_dir() {
            println!(
                "{} -> {} children, {} bytes",
                entry.relative,
                entry.child_count(),
                entry.total_size().unwrap_or(0)
            );
        }
        if let Some(metadata) = &entry.metadata {
            println!("{}: readonly={}", entry.name, metadata.readonly);
        }
    }
    for error in &tree.errors {
        eprintln!("{error}");
    }
    Ok(())
}
```

`Tree` también ofrece helpers de recorrido y búsqueda sobre todas las entradas
listadas:

- `iter()` devuelve un `TreeIter` en preorden y `for entry in &tree` produce la
  misma secuencia en preorden mediante `IntoIterator for &Tree`.
- `files()`, `directories()` y `symlinks()` filtran ese recorrido en preorden
  por tipo de entrada.
- `find(relative)` busca una entrada por ruta relativa a la raíz usando
  separador `/`; las barras invertidas se normalizan, se recortan el `./`
  inicial y las `/` circundantes, y una ruta vacía devuelve `None`.
- `extension_counts()` devuelve un `BTreeMap<String, usize>` de archivos
  listados por extensión en minúsculas; los archivos sin extensión se omiten.

```rust
use std::path::Path;

use dirrs::{Options, scan};

fn main() -> std::io::Result<()> {
    let tree = scan(Path::new("."), &Options::default())?;
    println!("{} entries, {} files", tree.count, tree.files().count());
    if let Some(entry) = tree.find("src/main.rs") {
        println!("found {} at relative path {}", entry.name, entry.relative);
    }
    let extensions = tree.extension_counts();
    println!("rust files: {}", extensions.get("rs").copied().unwrap_or(0));
    Ok(())
}
```

## Streaming con `visit`

`visit` entrega cada entrada listada a un callback en preorden sin construir un
`Tree` propio. Comparte filtrado, orden, límites, manejo de enlaces y
recolección de errores con `scan`, realiza solo lecturas del sistema de
archivos y devuelve un `WalkSummary`.

```rust
use std::path::Path;

use dirrs::{EntryKind, Options, visit};

fn main() -> std::io::Result<()> {
    let options = Options {
        include_sizes: true,
        ..Options::default()
    };
    let summary = visit(Path::new("."), &options, |entry| {
        let indent = "  ".repeat(entry.depth.saturating_sub(1));
        if entry.kind == EntryKind::Directory {
            println!("{indent}{}/", entry.name);
        } else {
            println!("{indent}{}", entry.name);
        }
    })?;
    println!(
        "{} entries, truncated: {} ({:?})",
        summary.count, summary.truncated, summary.truncated_by
    );
    for error in &summary.errors {
        eprintln!("{error}");
    }
    Ok(())
}
```

Cada `VisitEntry` lleva `name`, `path`, `relative`, `kind`, `depth` (las
entradas de nivel superior tienen profundidad `1`), `is_last` (último hijo de
su padre), `ancestors_last` (para cada ancestro desde el más externo hasta el
padre inmediato, si fue el último hijo de su propio padre), `size` opcional
para archivos cuando `include_sizes` está habilitado, `metadata` opcional y
`target` opcional para enlaces. Los tamaños recursivos de directorios no están
disponibles en modo streaming. `WalkSummary` contiene `count`, `stats`,
`truncated`, `truncated_by`, `metadata` opcional de la raíz y `errors`.

## Renderizado

`render_text` soporta `Connectors::Unicode` (`├──`, `└──`, `│`) y
`Connectors::Ascii` (`|--`, `` `-- ``, `|`) y sigue siendo un wrapper de
compatibilidad alrededor de `render_text_with` con `RenderOptions` por
defecto. `render_text_with` acepta:

- `connectors`: `Connectors::Unicode` (por defecto) o `Connectors::Ascii`.
- `root_label`: etiqueta personalizada de la raíz; `None` usa
  `tree.root.display()`.
- `show_root`: imprime la línea de la raíz antes de las entradas; por defecto
  `true`.
- `show_sizes`: imprime tamaños para las entradas que tengan uno; por defecto
  `true`.
- `size_format`: `SizeFormat::Human` (por defecto: `B`, `KiB`, `MiB`, `GiB`,
  `TiB`) o `SizeFormat::Bytes` (bytes crudos con sufijo `B`).
- `dirs_first`: muestra directorios antes que archivos en cada nivel,
  preservando el orden existente dentro de cada grupo; por defecto `false`.

```rust
use std::path::Path;

use dirrs::{Connectors, Options, RenderOptions, SizeFormat, render_text_with, scan};

fn main() -> std::io::Result<()> {
    let tree = scan(Path::new("."), &Options::default())?;
    let rendered = render_text_with(
        &tree,
        &RenderOptions {
            connectors: Connectors::Ascii,
            root_label: Some("project".to_string()),
            show_root: true,
            show_sizes: true,
            size_format: SizeFormat::Bytes,
            dirs_first: true,
        },
    );
    println!("{rendered}");
    Ok(())
}
```

`format_size(bytes, format)` formatea una cantidad de bytes con el
`SizeFormat` elegido. Los árboles están limitados por `max_entries`,
`max_files` y `max_depth` (que por defecto es `MAX_DEPTH = 64`; `None` es
ilimitado y las opciones de filtrado pueden omitir entradas
independientemente de los límites). Cuando se omiten entradas visibles,
`Tree::truncated` es verdadero, `Tree::truncated_by` reporta el motivo y el
texto renderizado agrega `... truncated at N entries`.

Los enlaces simbólicos se muestran como `name -> target`; por defecto no se
expanden, mientras que `follow_symlinks` sigue enlaces a directorios y
archivos y reporta ciclos de directorios como errores no fatales. Los metadatos
no se incluyen en el texto renderizado; quien llama puede usarlos desde el
modelo del árbol en su propia salida o serialización.

Consultá la [referencia de la API](04-api.md) para cada campo y función.
