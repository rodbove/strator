# Project files

A project is a folder. All files are JSON or images, so you can keep a project in Git.

```text
MyGame/
├── strator.json       project settings
├── characters.json    saved characters (when you save one)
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

A 3D tile has `x`, `z`, a `height` level and a `material`.

## characters.json

The file contains a list of saved characters.
Each character has an `id`, a `name` and a `look`.

## User settings

Strator keeps user settings in `~/.config/strator/`.
When `XDG_CONFIG_HOME` is set, Strator uses `$XDG_CONFIG_HOME/strator/`.

| File or folder | Content |
| --- | --- |
| `settings.json` | The selected language. |
| `recent.json` | The list of recent projects. |
| `locales/` | Extra language files. See [Add a language](add-a-language.md). |
