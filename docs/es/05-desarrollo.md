# Desarrollo

## Cadena de herramientas

- Rust 1.97.0 (edición 2024).
- Comandos `cargo` estándar; sin herramientas de build externas ni
  dependencias.
- El crate debe seguir siendo `std` puro, sin escrituras de archivos, acceso a
  red ni código inseguro. `scan` y `visit` son de solo lectura y solo leen
  metadatos y entradas de directorio del sistema de archivos.

## Estructura del repositorio

```text
dirrs/
├── .github/
│   ├── dependabot.yml
│   ├── ISSUE_TEMPLATE/
│   ├── pull_request_template.md
│   └── workflows/
│       ├── ci.yml
│       ├── release.yml
│       └── security.yml
├── CHANGELOG.md
├── CODE_OF_CONDUCT.md
├── CONTRIBUTING.md
├── Cargo.lock
├── Cargo.toml
├── LICENSE
├── README.md
├── SECURITY.md
├── docs/
│   ├── README.md
│   ├── en/
│   └── es/
├── examples/
│   └── tree.rs
├── scripts/
│   └── ci.sh
└── src/
    ├── lib.rs
    ├── platform/
    │   ├── mod.rs
    │   ├── unix/mod.rs
    │   ├── macos/mod.rs
    │   ├── windows/mod.rs
    │   └── fallback.rs
    ├── render.rs
    └── scan.rs
```

- `src/lib.rs` exporta los módulos y reexporta la API pública.
- `src/scan.rs` posee `Options`, `SortBy`, `Truncation`, `Metadata`, `Stats`,
  `ScanError`, `EntryKind`, `Entry`, `Tree`, `TreeIter`, `VisitEntry`,
  `WalkSummary`, `MAX_DEPTH`, `scan` y `visit`.
- `src/render.rs` posee `Connectors`, `SizeFormat`, `RenderOptions`,
  `format_size`, `render_text` y `render_text_with`; nunca toca el sistema de
  archivos.
- `src/platform/<os>/` contiene las reglas específicas del sistema de archivos
  del SO (detección de entradas ocultas) y expone los mismos helpers por
  backend; `platform/mod.rs` selecciona el backend del target con un fallback
  portable. Scanner y renderer se mantienen independientes del SO. Linux y
  otros Unix usan `unix/` (nombres con punto), macOS usa `macos/` (nombres con
  punto y la bandera `UF_HIDDEN` que asigna `chflags hidden`) y Windows usa
  `windows/` (nombres con punto y `FILE_ATTRIBUTE_HIDDEN`).
- Los tests unitarios viven en bloques inline `#[cfg(test)] mod tests` en el
  módulo que prueban; el comportamiento específico de macOS y Windows se prueba
  dentro de sus módulos de plataforma bajo la compuerta del target
  correspondiente. El escaneo, filtrado, orden, límites, streaming y manejo de
  enlaces se cubren en `src/scan.rs`; las opciones de renderizado y formateo se
  cubren en `src/render.rs`.

## Comprobaciones locales

Ejecutá el script de validación local antes de publicar:

```bash
bash scripts/ci.sh
```

Ejecuta formato, Clippy, tests, verificación de empaquetado, el chequeo de cero
dependencias y la auditoría de RustSec cuando `cargo-audit` está instalado. Las
órdenes individuales son:

```bash
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo package --locked --allow-dirty
```

Órdenes útiles adicionales:

```bash
cargo run --example tree -- .
cargo doc --no-deps --open
```

## Convenciones

- Mantener `scan` y `visit` de solo lectura: nunca escribir archivos, usar la
  red ni leer contenido de archivos. Los enlaces simbólicos se siguen solo
  cuando `Options::follow_symlinks` está habilitado, y los ciclos de
  directorios deben seguir siendo `ScanError` no fatales.
- Mantener el orden de entradas determinista: nombre de archivo ascendente por
  defecto, más el orden de `SortBy` seleccionado y la agrupación estable de
  `dirs_first` dentro de cada grupo.
- Mantener `scan` y `visit` alineados en filtrado, orden, límites, manejo de
  enlaces y recolección de errores; el modo streaming no expone tamaños
  recursivos de directorios.
- Mantener `render_text` y `render_text_with` sin IO para reutilizarlos con
  árboles propios; `render_text` sigue siendo un wrapper de compatibilidad
  alrededor de `render_text_with`.
- Mantener el crate sin dependencias y sin pánicos ante nombres inusuales.
- Actualizar juntas la documentación en inglés y español.
- Agregar tests unitarios para nuevas opciones y casos límite en el módulo
  correspondiente.
