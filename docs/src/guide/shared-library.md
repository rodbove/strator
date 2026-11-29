# The shared library

The shared library keeps characters, movements and assets for all your projects.
Export an item from one project, and then import it into a different project.

Strator keeps the shared library in `~/.config/strator/library/`.

## Export

| Item | How to export |
| --- | --- |
| Character | Open it in the **Character library** window, and then click **Export**. |
| Movement (3D) | Open it in the movement editor, and then click **Export**. |
| Asset (2D) | Click **Export** next to the asset in **Library > Assets**. |

When you export a character, Strator also exports the project movements that the character uses.

## Import

1. Click **Shared library** in the **Library** title.
2. Select a tab: **Characters**, **Movements** or **Assets**.
3. Click **Import** next to an item.

The project gets a copy of the item.
A change to the copy does not change the shared library.

When a movement is already in the project, Strator does not import it two times.

Click **x** to remove an item from the shared library. This does not change your projects.
