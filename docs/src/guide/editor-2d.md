# The 2D editor

The 2D editor has five areas:

- The **toolbar** at the top.
- The **project panel** on the left: scenes, entities and the library.
- The **scene view** in the center.
- The **Inspector** on the right.
- The **status bar** at the bottom. It shows messages, the zoom and the cursor position.

## Toolbar

| Control | Function |
| --- | --- |
| **Save** | Saves the scene. |
| **Undo**, **Redo** | Undo or redo a change in the scene. |
| **Select** | Selects, moves and resizes entities. |
| **Draw block** | Drag in the scene to draw a solid block. |
| **Snap** | Aligns positions and sizes to the grid. |
| **Play** | Starts [play mode](play-mode.md). |
| **Close project** | Saves and goes back to the launcher. |

## Scenes

- Click **+ New** to add a scene.
- Click a scene to open it.
- Right-click a scene to rename it, delete it or set it as the start scene.
  The start scene shows `(start)`.

## Entities

Click **+** to add one of these entities at the center of the view:

| Entity | Function |
| --- | --- |
| **Block** | A solid platform. The player collides with it. |
| **Decor** | A visual item. The player goes through it. |
| **Player** | The character that you control in play mode. A scene can have one player. |
| **Character** | A decor character. Select a random look or a look from the library. |

Click an entity in the list to select it.

## Library

- **Characters**: the saved characters of the project. See [Create and reuse characters](../tutorials/characters.md).
- **Assets**: the images of the project.
  - Click **+** to import PNG or JPEG files. You can also drop files on the window.
  - Click **Place** to add the image to the scene as decor.
  - Click **x** to delete the image from the project.

## Inspector

When you select an entity, the Inspector shows:

- **Name**, **Type** (block or decor), **Position** and **Size**.
- **Color**, or **Tint** when the entity uses a sprite.
- **Sprite**: an image from the assets.
- **Speed** and **Jump speed** for the player.
- The **Character** section, when the entity is a character.
- **Duplicate**, **To front**, **To back** and **Delete**.

When nothing is selected, the Inspector shows the **Scene** settings:
**Gravity**, **Background** and **Grid** size.

## Scene view

- Scroll to zoom.
- Drag with the middle or the right mouse button to move the view.
- Press **F** or **Home** to show all of the scene.

## Startup screens

Click **Startup screens** in the toolbar to edit the splash screens and the menu.
See [Startup screens](startup-screens.md).
