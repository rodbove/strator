# Play mode

Play mode runs the scene in the editor.
Changes in play mode are not saved.
When you stop, the scene is the same as before.

- Press **F5** or click **Play** to start.
  When the project has startup screens, they show first. See [Startup screens](startup-screens.md).
- Press **F6** or click **Stop** to stop.
- Press **Esc** to open the game settings. When the game settings do not use **Esc**, **Esc** stops play mode.
  See [Game settings](game-settings.md).
- Press **R** to put the player back at the start.

If the scene has no player, play mode shows a message.
Add a player in **Entities > +**.

## Play test options

Click **⚙** next to **Play** to select what shows before the scene:

| Option | Result |
| --- | --- |
| Show the splash screens | Play mode shows "Made with Strator" and your splash screens first. |
| Show the menu screen | Play mode shows the menu. Then a menu button starts the game. |

Turn off the options to go directly to the scene while you test a level.
Strator keeps the options in the project.

## 2D controls

| Key | Action |
| --- | --- |
| A, D, left and right arrows | Move |
| Space, W, up arrow | Jump. Hold to jump higher. |

## 3D controls

| Input | Action |
| --- | --- |
| W, A, S, D or arrows | Move. The directions follow the view. |
| Click a tile | Walk to the tile. |
| Shift | Run. Hold Shift while you move. |
| Space | Jump |
| Q, E | Turn the view |

The scene **Movement** setting can turn off the keyboard or the click movement.

## 3D character movements

A 3D character plays a movement for each state:

| State | When |
| --- | --- |
| Idle | The character stands. |
| Walk | The character moves. |
| Run | The character moves fast. |
| Jump | The character goes up. |
| Fall | The character goes down. |
| Land | The character touches the ground after a jump or a fall. |

Strator blends one movement into the next.
To change the movements of a character, see [The movement editor](movement-editor.md).

## Falls

When the player falls far below the level, the player starts again at the start point.
