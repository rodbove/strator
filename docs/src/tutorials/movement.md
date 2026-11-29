# Make a character movement

In this tutorial, you make a new walk for a 3D character.
Then you give the walk to the player.

You need a 3D project with a player character.
See [Make an isometric 3D scene](isometric-3d.md).

## Make a copy of the built-in walk

1. In **Library > Movements**, click **+**.
2. Select **Copy of a built-in > Walk**.

The movement editor opens. The character in the preview walks.

## Change the pose

1. Click **Pause**.
2. Click the first key on the timeline.
3. In **Body parts**, select **Torso**.
4. Move the **Bend** slider to `15°`. The character leans forward.
5. Click the next key, and do step 4 again.
6. Do the same for all the keys.
7. Click **Play** to see the result.

To make the arms swing more, select **Left upper arm** and change **Bend**.
Then click **Copy to other side**, and then **Mirror pose** if the two arms must swing in opposite directions.

## Rename the movement

1. In **Name**, type `Proud walk`.
2. Close the movement editor.

## Give the walk to the player

1. Select the player in the scene.
2. In the **Inspector**, find **Movements**.
3. In the **Walk** list, select **Proud walk**.
4. Press **F5**.
5. Move the player.

The player uses the new walk.

## Use the walk in a different project

1. Open **Proud walk** in the movement editor.
2. Click **Export**.
3. Open the other project.
4. Click **Shared library**, and then select the **Movements** tab.
5. Click **Import** next to **Proud walk**.

See [The shared library](../guide/shared-library.md).
