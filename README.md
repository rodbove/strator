# Strator

Strator is a game maker for 2D and 3D games. It is written in Rust and uses [Bevy](https://bevyengine.org).
You make levels in an editor, and then you play them in the same window.

**Documentation and tutorials:** <https://rodbove.github.io/strator/>

<p align="center">
  <img src="docs/src/images/movement-editor.png" alt="The 3D editor with the movement editor open" width="62%">
  <img src="docs/src/images/play-3d.png" alt="A 3D character runs in play mode" width="34%">
</p>

> Strator is in early development. File formats and features can change.

## Features

### 2D editor

- Draw blocks on a grid, and add decor and a player.
- Import PNG and JPEG images as assets. You can also drop files on the window.
- Platformer physics with variable jump height.

### 3D editor

- An isometric view that you can turn in steps of 90 degrees.
- Tools to paint, raise, lower and erase tiles, and to add boxes.
- Low-poly characters with a skeleton of 11 body parts.
- Keyboard movement and click-to-walk movement with path finding.

### 3D game rules

- Pickups that add items to the player inventory, or give hearts back.
- Rivals that stand, wander, patrol or chase the player.
- Health, a time limit and goals: collect items, reach a place or survive.
- Win and lose screens, or a built-in end panel.
- Story messages with a speaker and translations, from triggers and pickups.
- Doors between scenes, with arrival points. A door opens on walk-in or on a key press, and can keep the items and the state of each scene.

### Characters and movements

- A character library for each project. Change the body, hair, top, bottom and shoes.
- A movement editor for 3D characters, with keys on a timeline.
- 7 built-in movements: idle, walk, run, jump, fall, land and wave.
- Each character can have its own movement for each state, and custom movements for game logic.

### Startup screens

- A "Made with Strator" screen, then your own splash screens, for example a logo or an advisory.
- A free-layout editor: place texts, images and buttons on a 1280 × 720 canvas.
- A skip rule for each splash screen: any time, after a time or never.
- A menu screen with buttons that start the game, open a scene, open the settings or quit.
- Screen effects: 3D text with depth, outline, glow and shadow. Button shapes, gradients, shadows, image backgrounds and hover and press styles.
  Animate items with entrance effects, loop effects and custom keys, and preview the animations in the editor.
- A game settings screen: resolution, full screen, VSync, graphics quality, text size, volume and language.
  Select the settings that show and the style. The player can open the settings from the menu or with a key during the game.
- Game translations: add languages to the game and translate the texts and buttons of the startup screens.

### For all projects

- Play mode in the editor. Press **F5** to play and **F6** to stop. **Esc** opens the game settings.
  You can show or skip the startup screens while you test.
- Undo and redo, and automatic save of the library files.
- A shared library: export characters, movements and assets from one project, and import them into a different project.
- Translations: English and Portuguese (Brazil) are included. You can add a language with a JSON file.
- Projects are folders with JSON files and images, so you can keep them in Git.

## Quick start

You need [Rust](https://rustup.rs). The repository selects the correct Rust version.
On Linux, you also need these packages (Debian and Ubuntu names):
`pkg-config`, `libudev-dev`, `libasound2-dev`, `libwayland-dev`, `libxkbcommon-dev`.

1. Get the source code:

   ```sh
   git clone https://github.com/rodbove/strator.git
   cd strator
   ```

2. Start Strator:

   ```sh
   cargo run -p strator
   ```

3. In the launcher, create a 2D or a 3D project.

To open a project immediately, give its folder: `cargo run -p strator -- path/to/MyGame`.

The first build takes some minutes. The next builds are faster.

## Learn

| Topic | Page |
| --- | --- |
| First steps | [Your first project](https://rodbove.github.io/strator/getting-started/first-project.html) |
| 2D | [Make a 2D platformer level](https://rodbove.github.io/strator/tutorials/platformer-2d.html) |
| 3D | [Make an isometric 3D scene](https://rodbove.github.io/strator/tutorials/isometric-3d.html) |
| Characters | [Create and reuse characters](https://rodbove.github.io/strator/tutorials/characters.html) |
| Movements | [Make a character movement](https://rodbove.github.io/strator/tutorials/movement.html) |
| Startup screens | [Add a logo and a menu](https://rodbove.github.io/strator/tutorials/logo-and-menu.html) |
| A short game | [Make a short game: The Tide Trial](https://rodbove.github.io/strator/tutorials/tide-trial/index.html) |
| Shortcuts | [Keyboard shortcuts](https://rodbove.github.io/strator/reference/shortcuts.html) |

To play the example game:

```sh
cargo run -p strator -- examples/TideTrial
```

## Repository layout

| Folder | Content |
| --- | --- |
| `apps/strator` | The editor application: launcher, 2D and 3D editors, play mode. |
| `apps/strator/locales` | The built-in language files. |
| `crates/strator-project` | Project files, scenes, libraries, startup screens and the shared library. |
| `crates/strator-library` | Characters, the 3D character model and movements. |
| `examples/TideTrial` | The finished game of the Tide Trial tutorial. |
| `crates/strator-physics2d` | 2D platformer physics. |
| `crates/strator-physics3d` | 3D physics and path finding. |
| `crates/strator-i18n` | Language files and translation. |
| `docs` | The documentation site (mdBook). |

## Contribute

Before you open a pull request, run these checks:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --no-default-features --locked -- -D warnings
cargo test --workspace --no-default-features --locked
cargo deny check
```

See [Contribute](https://rodbove.github.io/strator/reference/contribute.html) for more information.
To translate Strator, see [Add a language](https://rodbove.github.io/strator/reference/add-a-language.html).

## License

Strator has a dual license. You can choose one of these licenses:

- MIT license ([LICENSE-MIT](LICENSE-MIT))
- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
