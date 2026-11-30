# Project files

A project is a folder. All files are JSON or images, so you can keep a project in Git.

```text
MyGame/
├── strator.json       project settings
├── characters.json    saved characters (when you save one)
├── motions.json       movements (3D, when you make one)
├── startup.json       splash screens and menu (when you make one)
├── scenes/
│   └── Main.json      one file for each scene
└── assets/
    └── tree.png       imported images
```

## strator.json

| Field | Meaning |
| --- | --- |
| `name` | The project name. |
| `kind` | `"2d"` or `"3d"`. |
| `format` | The file format version. |
| `start_scene` | The scene that play mode and the editor open first. |

## Scenes

A 2D scene contains `gravity`, `background`, `grid` and a list of `entities`.
A 3D scene contains `gravity`, `background`, `movement`, a list of `tiles` and a list of `entities`.

Each entity has an `id`, a `name`, a `position`, a `size`, a `color` and a `kind`.
The `kind` is `block`, `decor` or `player`.
A character entity also has a `character` field with its look.
A 3D character entity can also have a `motions` field.
The field tells which movement the character plays for each state.

A 3D tile has `x`, `z`, a `height` level and a `material`.

## characters.json

The file contains a list of saved characters.
Each character has an `id`, a `name` and a `look`.
A character can also have `motions`, the same as a 3D character entity.

## motions.json

The file contains a list of movements. Each movement has:

| Field | Meaning |
| --- | --- |
| `name` | The movement name. |
| `duration` | The length in seconds. |
| `looping` | `true` when the movement plays again from the start. |
| `keys` | A list of keys. |

Each key has a `time` in seconds, a `lift` for the height of the hips and a `bones` map.
The map gives three angles in degrees for each body part: bend, twist and tilt.
A body part that is not in the map has the angles `0, 0, 0`.

A `motions` field on a character points to a movement in one of two ways:

- `{"source": "builtin", "id": "walk"}` is a built-in movement.
- `{"source": "project", "id": 3}` is a movement in `motions.json`.

## startup.json

| Field | Meaning |
| --- | --- |
| `splashes` | A list of splash screens, in the order that they show. |
| `menu` | The menu screen. The field is not there when the project has no menu. |
| `play_test` | The play test options: `splashes` and `menu`, `true` or `false`. |
| `settings` | The game settings. See [Game settings](#game-settings). |

Each screen has a `name`, a `background` color, a list of `items`, a `duration` and a `fade` time in seconds, and a `skip` rule.
The `skip` rule is `{"rule": "any"}`, `{"rule": "after", "seconds": 1.5}` or `{"rule": "never"}`.

All screens use a canvas of 1280 × 720 units.
Each item has an `id`, a `rect` with `[x, y, width, height]` on the canvas, and a `kind`:

| Kind | Fields |
| --- | --- |
| `text` | `text`, `translations`, `size`, `color`, `align` (`left`, `center` or `right`) |
| `image` | `asset`, a file name in `assets/` |
| `button` | `text`, `translations`, `size`, `color`, `fill`, `action` |

A button `action` is `{"do": "start"}`, `{"do": "scene", "scene": "Level 2"}`, `{"do": "settings"}` or `{"do": "quit"}`.
The `translations` field has one text for each language code, for example `{"pt-BR": "Iniciar"}`.
The field is not there when the item has no translations.

### Game settings

| Field | Meaning |
| --- | --- |
| `languages` | A list of `code` and `name`. The first language is the primary language. |
| `shown` | The settings that show, `true` or `false`: `resolution`, `fullscreen`, `vsync`, `graphics`, `text_scale`, `master_volume`, `music_volume`, `effects_volume`, `language`. |
| `defaults` | The default values. The fields have the same names as in `shown`. `resolution` is `[width, height]`. `graphics` is `low`, `medium` or `high`. Volumes and `text_scale` are numbers, where 1 is 100%. |
| `style` | `title`, `title_translations`, `backdrop`, `panel`, `text` and `accent` colors, `text_size` and `align`. |
| `in_game` | `enabled`, `true` or `false`, and `keys`: a list of `escape`, `tab`, `p`, `m`, `f1` or `f10`. |

## User settings

Strator keeps user settings in `~/.config/strator/`.
When `XDG_CONFIG_HOME` is set, Strator uses `$XDG_CONFIG_HOME/strator/`.

| File or folder | Content |
| --- | --- |
| `settings.json` | The selected language. |
| `recent.json` | The list of recent projects. |
| `locales/` | Extra language files. See [Add a language](add-a-language.md). |
| `library/` | The shared library. See [The shared library](../guide/shared-library.md). |
