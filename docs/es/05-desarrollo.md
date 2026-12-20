# Desarrollo

## Cadena de herramientas

- Rust 1.97.0 (edición 2024).
- Comandos `cargo` estándar; sin herramientas de build externas ni
  dependencias.
- El crate debe seguir siendo `std` puro, sin escrituras de archivos, acceso a
  red ni código inseguro.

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
- `src/scan.rs` posee `Options`, `Metadata`, `Stats`, `ScanError`, `EntryKind`,
  `Entry`, `Tree`, `MAX_DEPTH` y `scan`.
- `src/render.rs` posee `Connectors` y `render_text`; nunca toca el sistema de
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
  correspondiente.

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

- Mantener `scan` de solo lectura y sin seguir enlaces simbólicos.
- Mantener el orden de entradas determinista (ordenar por nombre de archivo).
- Mantener `render_text` sin IO para reutilizarlo con árboles propios.
- Mantener el crate sin dependencias y sin pánicos ante nombres inusuales.
- Actualizar juntas la documentación en inglés y español.
- Agregar tests unitarios para nuevas opciones y casos límite en el módulo
  correspondiente.
