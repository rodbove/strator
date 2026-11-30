# Make a 2D platformer level

In this tutorial, you make a small level and play it.

## Before you start

[Create a 2D project](../getting-started/first-project.md).
The `Main` scene contains a floor and a player.

## Add platforms

1. Press **B** to select the **Draw block** tool.
2. In the scene, drag to draw a block.
   **Snap** aligns the block to the grid.
3. Draw two or three more blocks at different heights.
   Keep each gap small, so that the player can jump it.
4. Press **V** to select the **Select** tool.
5. Click a block to select it. Drag it to move it.
   Drag a corner or an edge to change its size.

## Change the look of a block

1. Select a block.
2. In the **Inspector**, click the **Color** field and select a color.
3. To use an image, import it first.
   In **Library > Assets**, click **+** and select a PNG or JPEG file.
   You can also drop image files on the window.
4. Select the block again. In **Sprite**, select the image.

## Add a character

1. In **Entities**, click **+**.
2. Select **Character > Random character**.
3. A character appears at the center of the view.
   Characters are decor. They do not collide with the player.

## Play the level

1. Press **F5** or click **Play**.
2. Use these keys:
   - **A** and **D** or the arrow keys move the player.
   - **Space**, **W** or the up arrow jumps.
     Hold the key to jump higher.
   - **R** puts the player back at the start.
   - **F6** stops play mode. **Esc** opens the game settings.
3. If the player falls out of the level, the player starts again at the start point.

## Tune the player

1. Select the player.
2. In the **Inspector**, change **Speed** and **Jump speed**.
3. To change the gravity, click an empty area in the scene.
   The **Scene** settings show. Change **Gravity**.
4. Play the level again to test the changes.
