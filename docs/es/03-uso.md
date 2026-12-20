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

`scan` ordena las entradas por nombre de archivo en cada nivel y omite las
entradas ocultas por defecto. `render_text` imprime la ruta raíz seguida de una
línea por entrada:

```text
src
├── lib.rs
└── scan.rs
```

## Opciones

```rust
use std::path::Path;

use dirrs::{Connectors, Options, render_text, scan};

fn main() -> std::io::Result<()> {
    let options = Options {
        hidden: true,
        dirs_only: false,
        include_sizes: true,
        include_metadata: true,
        max_entries: Some(500),
        skip_dirs: vec!["target".to_string(), "node_modules".to_string()],
    };
    let tree = scan(Path::new("."), &options)?;
    println!(
        "{} entries, truncated: {}",
        tree.count, tree.truncated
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

- `hidden` incluye nombres que empiezan con `.` y, en Windows, entradas marcadas
  con el atributo de oculto del sistema de archivos.
- `dirs_only` lista solo directorios; archivos y enlaces se omiten.
- `include_sizes` completa `Entry::size` con bytes de archivos y totales
  recursivos para directorios.
- `include_metadata` completa `Entry::metadata` y `Tree::metadata` con
  `Metadata` portable (`len`, `readonly`, timestamps opcionales). Los metadatos
  se devuelven como datos; la librería no los imprime.
- `max_entries` limita las entradas listadas; `Some(0)` no lista entradas y
  marca `truncated` si existen entradas visibles.
- `skip_dirs` omite directorios cuyos nombres coincidan con una entrada; la
  coincidencia aplica a nombres de directorio en cualquier nivel.

## Trabajar con el modelo

`Tree` guarda la ruta raíz, las `entries` de nivel superior, el `count` total
listado, la bandera `truncated`, los `metadata` opcionales de la raíz y los
`errors` no fatales. Cada `Entry` tiene:

- `name`, `path` completa y `relative` con separador `/`;
- `kind` como `EntryKind::{Directory, File, Symlink}`;
- `size` opcional (bytes de archivo o total recursivo de directorio) y
  `metadata` opcional;
- `target` opcional para enlaces;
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

## Renderizado

`render_text` soporta `Connectors::Unicode` (`├──`, `└──`, `│`) y
`Connectors::Ascii` (`|--`, `` `-- ``, `|`). El resultado está limitado por
`Options::max_entries` y el límite interno de seguridad `MAX_DEPTH = 64`;
cuando se omiten entradas visibles, `Tree::truncated` es verdadero y el texto
agrega `... truncated at N entries`.

Los enlaces simbólicos se muestran como `name -> target` y nunca se expanden.
Los metadatos no se incluyen en la salida de `render_text`; quien llama puede
usarlos desde el modelo del árbol en su propia salida o serialización.

Consultá la [referencia de la API](04-api.md) para cada campo y función.
