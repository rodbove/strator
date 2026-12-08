# The 3D editor

The 3D editor shows the scene from an isometric view.
It has the same areas as the [2D editor](editor-2d.md).

## World units

- One tile is one unit wide and one unit deep.
- Each tile has a height level from -4 to 24. One level is half a unit.
- The player is 1.8 units tall.

## Tools

| Tool | Key | Function |
| --- | --- | --- |
| **Select** | 1 or V | Click an entity to select it. Drag it to move it. |
| **Paint tiles** | 2 or B | Drag to paint tiles with the brush material and height. |
| **Raise** | 3 | Click a tile to make it one level higher. |
| **Lower** | 4 | Click a tile to make it one level lower. |
| **Erase** | 5 or X | Drag to remove tiles. |
| **Box** | 6 | Click a surface to put a box of one unit on it. |

When **Paint tiles** is active, the **Brush** settings show in the Inspector.
Select a **Material** and a **Height**.

## Materials

**Grass**, **Dirt**, **Stone**, **Sand**, **Water** and **Wood**.
All materials are solid.
In play mode, click-to-move paths do not go on water.

## View

- Scroll to zoom.
- Drag with the middle or the right mouse button to move the view.
- Press **Q** or **E**, or click the turn buttons, to turn the view by 90 degrees.
- Press **F** or **Home** to show all of the scene.

## Entities

Click **+** in **Entities** to add a **Box**, a **Player**, a **Pickup**, a **Rival**, a **Trigger**, a **Door**, an **Arrival point** or a **Character**.
To make a game with these entities, see [3D game rules](game-rules-3d.md).
With the **Select** tool:

- The arrow keys move the selected entity. The directions follow the view.
- **Page Up** and **Page Down** change its height.
- Hold **Shift** for small steps.

## Scene settings

Click an empty area to show the **Scene** settings:

- **Gravity**
- **Background**
- **Movement**: how the player moves in play mode.

## Library

The 3D library has **Characters** and **Movements**.
To make and change movements, see [The movement editor](movement-editor.md).
To use characters and movements in other projects, see [The shared library](shared-library.md).

## Startup screens

Click **Startup screens** in the toolbar to edit the splash screens and the menu.
See [Startup screens](startup-screens.md).
