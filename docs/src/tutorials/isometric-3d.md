# Make an isometric 3D scene

In this tutorial, you build a small 3D area and walk in it.

## Before you start

[Create a 3D project](../getting-started/first-project.md).
The `Main` scene contains grass, a stone plateau, sand, water, three boxes and a player.

## Move the view

- Scroll the mouse wheel to zoom.
- Drag with the middle or the right mouse button to move the view.
- Press **Q** or **E** to turn the view by 90 degrees.
- Press **F** to show all of the scene.

## Paint the ground

1. Press **2** to select the **Paint tiles** tool.
2. In the **Brush** settings on the right, select a material, for example **Sand**.
3. Set **Height** to `0`.
4. In the scene, drag over the tiles to paint them.
   When there is no tile, the brush adds one.

## Make hills and holes

1. Press **3** to select the **Raise** tool.
2. Click a tile. Each click makes the tile higher by half a unit.
3. Press **4** to select the **Lower** tool. Click a tile to make it lower.
4. Press **5** to select the **Erase** tool. Drag to remove tiles.

The player can walk up a step of one height level.
Higher steps need a jump.

## Add boxes

1. Press **6** to select the **Box** tool.
2. Click the top of a tile or of a box.
   A box of one unit appears on that surface.
3. Press **1** to select the **Select** tool.
4. Click a box. Use the arrow keys to move it.
   **Page Up** and **Page Down** change its height.

## Play the scene

1. Press **F5** or click **Play**.
2. Use these controls:
   - **W**, **A**, **S** and **D** or the arrow keys move the player.
     The directions follow the view.
   - Click a tile. The player walks there and goes around boxes and water.
   - **Space** jumps.
   - **Q** and **E** turn the view.
   - **R** puts the player back at the start.
   - **F6** stops play mode. **Esc** opens the game settings.

## Select how the player moves

1. Click an empty area in the scene to show the **Scene** settings.
2. In **Movement**, select one of these options:
   - **Keyboard (WASD)**
   - **Click to move**
   - **Keyboard and click**
