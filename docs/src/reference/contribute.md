# Contribute

## Repository structure

| Folder | Content |
| --- | --- |
| `apps/strator` | The editor application. |
| `crates/strator-project` | Project files, scenes and the character library. |
| `crates/strator-library` | The built-in character parts for 2D and 3D. |
| `crates/strator-physics2d` | 2D character physics. |
| `crates/strator-physics3d` | 3D character physics and grid pathfinding. |
| `crates/strator-i18n` | Language files and text lookup. |
| `docs` | This book. |

## Checks

Each pull request must pass these checks:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --no-default-features --locked -- -D warnings
cargo test --workspace --no-default-features --locked
cargo deny check
```

## Build this book

1. Install mdBook:

   ```sh
   cargo install mdbook --locked
   ```

2. Build and open the book:

   ```sh
   mdbook serve docs --open
   ```

The book is published to GitHub Pages when a change to `docs/` is merged to `master`.
