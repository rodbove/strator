# Phase 1: Foundation

## Goal

Make a Cargo workspace with engine-free foundation crates.
Copy the crates from The Scene and remove all game content.
Do not add Bevy in this phase.
Do not change The Scene.

Source: `../the-scene` at commit `313c594`.

## Layer rules

- Foundation crates do not depend on Bevy.
- Engine crates never depend on a game crate.
- Crate names use the `strator-` prefix.

## Tasks

### 1. Workspace

1. Create the root `Cargo.toml` with `resolver = "3"` and `edition = "2024"`.
2. Copy the `dev` profiles from The Scene (`opt-level = 1`, dependencies at `opt-level = 3`).
3. Add `rust-toolchain.toml` and pin the stable version.
4. Add shared versions in `[workspace.dependencies]`: `glam`, `serde`, `serde_json`, `rapier3d`.
5. Add the license files: MIT OR Apache-2.0.

### 2. Provenance log

1. Create `docs/provenance.md`.
2. For each copied file, record the source path and the source commit.
3. Use this log to port later fixes from The Scene by hand.

### 3. `strator-math`

1. Move the spline and geometry code from `scene-world` (`spline.rs`, `geometry.rs`) into this crate.
2. Re-export `glam`.
3. Copy the related tests.

### 4. `strator-vehicle`

1. Copy `scene-vehicle` (`assists`, `car`, `drivetrain`, `sim`, `specs`, `terrain`, `tire`, `dummy`).
2. Move `strip.rs` out. It is drag-strip logic, not vehicle physics. Keep it for task 7.
3. Remove names and values of real cars from defaults. Keep one generic sample car for tests.
4. Copy the related tests.

### 5. `strator-world`

1. Copy the road network, map, nav and file IO from `scene-world` (`map`, `nav`, `files`).
2. Remove the Sao Paulo layout and `bairro.json`.
3. Keep one small generic test map in `fixtures/`.
4. Depend on `strator-math` for splines.

### 6. `strator-gameplay`

1. Copy the data models from `scene-world`: `cutscenes`, `events`, `missions`, `npcs`, `places`.
2. Remove the story content and the references to The Scene.
3. Keep only serde types, loaders and validation.
4. Add a link check that finds missing references between missions, events, cutscenes and NPCs.

### 7. `strator-race` (optional module)

1. Copy `scene-race` (`drag`, `strip`) and `scene-vehicle/strip.rs`.
2. Mark the crate as a genre module, not a core crate.
3. Decision: keep in Phase 1, or move to a later phase.

### 8. Checks

1. Add `scripts/check.sh` that runs `cargo fmt --check`, `cargo clippy -D warnings` and `cargo test`.
2. Add a layer check that fails when a foundation crate depends on `bevy`.
3. Add a content check that fails when a crate contains "Sao Paulo", "the-scene" or "scene-" names.

## Out of scope

- `scene-core` (catalog, garage, wager, story, ai). This is game logic for The Scene.
- All Bevy code: runtime, editors, rendering, audio, UI.
- 2D support.
- Changes to The Scene.

## Exit criteria

1. `scripts/check.sh` passes.
2. No crate depends on Bevy.
3. No crate contains content from The Scene.
4. `docs/provenance.md` lists every copied file.

## Open decisions

1. License: decided, MIT OR Apache-2.0.
2. Task 7: keep `strator-race` in Phase 1 or not.
3. Physics: keep `rapier3d`, or evaluate `avian` before the 2D phase.
