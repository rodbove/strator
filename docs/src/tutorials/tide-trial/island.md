# 2. Build the island

In this part, you make the ground, the hill, the trees and the signal tower.
See [The 3D editor](../../guide/editor-3d.md) for all the tools.

![The finished island in the editor](../../images/tide/overview.png)

## Rename the scene

1. In **Scenes**, right-click `Main`.
2. Rename the scene to `Island`.

## Make the ground

1. Press **5** to select the **Erase** tool. Remove the starter tiles.
2. Press **2** to select the **Paint tiles** tool.
3. Select **Water** and set **Height** to `-1`. Paint a large square, approximately 26 by 26 tiles.
4. Select **Grass** and set **Height** to `0`. Paint a round island in the water, approximately 20 tiles across.
5. Select **Sand**. Paint a beach of two tiles around the grass.
6. Select **Water** with **Height** `-1`. Paint a small pond on the west side.

## Make the Bell Rock

1. Select **Stone** and set **Height** to `1`.
2. Paint a round platform of 4 by 4 tiles at the center.
3. Select **Dirt** with **Height** `0`. Paint a ring around the platform.
4. Paint a dirt path from the south beach to the platform.

## Make the hill

The player can walk up one height level at a time.
Make the hill in steps:

1. On the north side, paint a circle of 7 tiles across with **Grass**, **Height** `1`.
2. Paint a smaller circle on it with **Stone**, **Height** `2`.
3. Paint the top, 3 tiles across, with **Stone**, **Height** `3`.

## Add the trees

A tree has two boxes: a trunk that blocks the player, and leaves that do not.

1. Click **+** in **Entities**, then click **Box**.
2. Set **Size** to `0.35`, `1.2`, `0.35`. Set a brown color. Name it `Tree 1`.
3. Add a second box above the trunk. Set **Size** to `1.2`, `1.1`, `1.2` and a green color.
4. Set the **Type** of the leaves to **Decor**. The player walks under decor boxes.
5. Select the trunk and click **Duplicate**. Move the copy to a new place.
6. Do the same for the leaves. Put most trees on the east side.

## Add the signal tower

1. Add a box on the top of the hill.
2. Name it `Signal Tower`.
3. Set **Size** to `1`, `3`, `1` and a wood color.
4. Add a small orange **Decor** box on the top of the tower. Name it `Signal Fire`.

![The signal tower on the hill](../../images/tide/tower.png)

Save the scene with **Ctrl+S**.

Next: [Add the characters](characters.md).
