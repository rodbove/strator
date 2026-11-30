# 4. Add the game rules

In this part, you add the supplies and set the hearts, the time limit and the goals.
See [3D game rules](../../guide/game-rules-3d.md) for all the settings.

## The supplies

1. Click **+** in **Entities**, then click **Pickup**.
2. Keep the item name `Supplies`.
3. Put the pickup near the Bell Rock.
4. Add 5 more supplies. Put some near the rivals, so the player must take a risk.

The game needs 4 supplies, and the island has 6.
The player can choose which supplies to get.

## The water flasks

A water flask gives one heart back.

1. Add a pickup on the west side, near the pond.
2. Set **Item** to `Water flask`.
3. Set **Heal** to `1`.
4. Set a light blue color.
5. Add one more water flask on the east side.

![A water flask pickup](../../images/tide/pickup.png)

## The rules

1. Click an empty area of the scene to see the scene settings.
2. In **Game rules**, set **Health** to `3`.
3. Set **Time limit** to `180` seconds.
4. Click **Add goal**. Select **Collect**, type `4` and select `Supplies`.
5. Click **Add goal**. Select **Reach** and select `Signal Tower`.

The player now wins with 4 supplies at the signal tower.
The player loses when the hearts or the time end.

Press **F5** to try the game. Press **F6** to stop.

Next: [Tell the story](story.md).
