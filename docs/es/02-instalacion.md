# Instalación

## Requisitos

- Rust 1.97.0 o superior (edición 2024).
- Cadena de herramientas `cargo` estándar; sin librerías del sistema ni
  programas externos.

## Agregar la dependencia

```bash
cargo add dirrs
```

O agregala manualmente a `Cargo.toml`:

```toml
[dependencies]
dirrs = "0.1.0"
```

## Desarrollo local

Cuando trabajes con un checkout local junto a otro repositorio, parcheá
crates.io en un `.cargo/config.toml` local:

```toml
[patch.crates-io]
dirrs = { path = "../dirrs" }
```

El crate no tiene dependencias externas, así que no hace falta otra
configuración.
