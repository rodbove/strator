# Screen effects

You can give texts, images and buttons on the startup screens a look and an animation.

![A menu with 3D text and button designs](../images/menu-effects.png)

## Preview the animations

The bar above the canvas controls the preview:

- Click **▶** to play the animations of the screen. Click **⏸** to pause.
- Move the playhead to see the screen at a time.
- Click **⏹** to stop the preview. The canvas then shows all items at rest, so you can move and resize them easily.

On a splash screen, the playhead goes to the screen duration.
On the menu screen, the playhead goes to the end of the longest animation.
During the preview, move the pointer on a button to see its hover style.

## Text look

Select a text. Open **Look** in the right panel.

| Setting | Result |
| --- | --- |
| 3D depth | Draws the side of the text, so that the text looks 3D. 0 is flat text. |
| Side direction | The direction of the side, in degrees. |
| Side color | The color of the side. The side gets darker at the back. |
| Highlight | Adds a light edge on the side opposite the depth. |
| Outline | A line around the letters, with its width and color. |
| Glow | A soft light around the letters, with its size and color. |
| Shadow | A shadow below the text, with its offset, softness, color and opacity. |

Click **Reset the look** to go back to plain text.

## Button design

Select a button. Open **Look** in the right panel.

| Setting | Result |
| --- | --- |
| Shape | **Flat**, **Rounded**, **Pill**, **Outline** or **Beveled 3D**. |
| Corner radius | The size of the round corners. |
| Bevel depth | The height of the side of a beveled button. A press pushes the button down. |
| Border | A line around the button, with its width and color. |
| Gradient | The fill changes from the button color at the top to a second color at the bottom. |
| Shadow | A shadow below the button. |
| Background image | An imported image as the button background. **Image corner** sets the corner size in pixels. The corners do not stretch. |

**Hover and press** sets how the button reacts when the player selects it:

| Setting | Result |
| --- | --- |
| Hover effect | **Grow** makes the button larger. **Lift** moves the button up. **Glow** adds a light around the button. |
| Hover color | The fill when the button is selected. **Automatic** makes the fill lighter. |
| Hover text color | The text color when the button is selected. |
| Press color | The fill when the player presses the button. |

The player selects a button with the mouse or with the keys.
**Text look** sets a 3D depth, an outline, a glow and a shadow for the button text.

## Animation

Select an item. Open **Animation** in the right panel. An animation has three parts.
Strator adds the three parts together.

### Entrance

The entrance shows how the item comes onto the screen.

| Effect | Result |
| --- | --- |
| Fade in | The item becomes visible. |
| Slide left, right, up, down | The item moves into its place. |
| Pop | The item grows from nothing. |
| Zoom in | The item shrinks from a large size. |
| Drop in | The item falls from above. |
| Spin in | The item turns and grows. |
| Typewriter | The text shows one letter at a time. |

**Delay** is the time before the entrance starts. The time starts when the screen shows.
**Duration** is the length of the entrance.
**Ease** sets how the movement starts and stops. **Overshoot** goes past the end and comes back. **Bounce** bounces at the end.

### Loop

A loop effect repeats after the entrance ends.

| Effect | Amount |
| --- | --- |
| Pulse | The scale change, for example 0.06 |
| Bob | The distance up and down |
| Sway | The angle, in degrees |
| Shake | The distance |
| Blink | The opacity change, from 0 to 1 |
| Glow | The glow strength, from 0 to 1 |
| Spin | The number of turns in each period |

**Period** is the time for one cycle.

### Keys

Keys make a custom animation.
Each key sets a move, a scale, a rotation and an opacity at a time.
Strator blends the values between the keys.

1. Move the playhead to a time.
2. Click **Add key**. The new key keeps the values at the playhead.
3. Open the key and change its values.
4. Set **Ease** to select how the values change from the previous key.

Select **Repeat the keys** to play the keys again and again.
Click **Go to key** to move the playhead to the key.

![The look and animation settings of a text](../images/effects-editor.png)
