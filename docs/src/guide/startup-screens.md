# Startup screens

Startup screens show before the game starts:

1. **Made with Strator**. This screen always shows first. You cannot change it.
2. Your splash screens, for example a studio logo or an advisory.
3. A menu screen, when the project has one.

![The startup screens editor with a menu screen](../images/startup-editor.png)

## Open the startup screens editor

Click **Startup screens** in the toolbar. Click it again to go back to the scene.
The scene tools are not in the toolbar while the startup screens editor is open.

The top of the editor shows the screens in the order that they show:

- Click a screen to edit it.
- Click **+ Splash** to add a splash screen.
- Click **+ Menu** to add a menu screen. A project has one menu screen at most.
- Click **Settings** to edit the settings screen. See [Game settings](game-settings.md).

## The canvas

All screens use a canvas of 1280 × 720 units.
On a different window size, Strator scales the canvas to fit. The background color fills the rest of the window.

- Click an item to select it.
- Drag an item to move it. When **Snap** is on, items move in steps of 10 units. Hold Shift to move without snap.
- When the center of an item is near the center of the canvas, the item snaps to the center. A red line shows.
- Drag the square at the bottom-right corner to change the size.

## Items

Use the buttons above the canvas to add items:

| Item | Use |
| --- | --- |
| Text | A title, a credit or an advisory. You can set the size, the color and the alignment. |
| Image | A logo or a background. Select an asset of the project, or click **Import image...** |
| Button | A menu button. Only the menu screen can have buttons. |

An image keeps its aspect ratio inside its rectangle.
Items show in the order of the **Items** list. The item at the top of the list shows in front.
Use **Bring forward** and **Send backward** to change the order.

To add 3D text, button designs and animations, see [Screen effects](screen-effects.md).

## Screen settings

| Setting | Meaning |
| --- | --- |
| Name | The name in the list of screens. |
| Background | The color behind all items. |
| Duration | How long a splash screen shows, in seconds. |
| Fade | The time to fade in from black and out to black, in seconds. |
| Skip | When a player can skip a splash screen. |

The skip rules are:

| Rule | Result |
| --- | --- |
| Any time | Any key or click goes to the next screen. |
| After a time | The player can skip after the time that you set. |
| Never | The screen shows for its full duration. |

Use **Show earlier** and **Show later** to change the order of the splash screens.

## Menu buttons

Each button has an **On click** action:

| Action | Result |
| --- | --- |
| Start the game | Starts the game. In play test, Strator opens the scene that is open in the editor. |
| Open scene | Starts the game in the scene that you select. |
| Open the settings | Opens the settings screen. See [Game settings](game-settings.md). |
| Quit | Closes the game. In play test, Strator goes back to the editor. |

A player can select a button with the mouse, or with Up, Down and Tab. Enter or Space uses the button.

To translate the texts and the buttons, see [Translate the game](game-settings.md#translate-the-game).

When you rename a scene, the buttons that open it use the new name.
When you delete a scene, the buttons that open it change to **Start the game**.

## Play test

The startup screens show when you click **Play**.
To skip them while you test a level, click **⚙** next to **Play**. See [Play mode](play-mode.md).
