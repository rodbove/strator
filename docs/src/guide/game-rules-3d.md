# 3D game rules

A 3D scene can contain game entities.
Game entities make the player collect items, avoid rivals and complete goals.

## Pickups

A pickup is an item that the player collects.
The player collects a pickup when the player touches it.

To add a pickup:

1. Click **+** in **Entities**.
2. Click **Pickup**.
3. Move the pickup to its place.

| Setting | Meaning |
| --- | --- |
| Item | The name of the item, for example `Supplies`. Click **▼** to use a name from the scene. |
| Amount | How many items the player gets. |
| Color, size | How the pickup looks. |

In play mode, pickups turn and move up and down.
Pickups with the same item name add to the same count.

## Items panel

In play mode, the **Items** panel shows each item of the scene and its count.
The panel uses the colors of the game settings style. See [Game settings](game-settings.md).

## Rivals

A rival is a character that moves on its own.
A rival can chase the player.
When a rival touches the player, the player goes back to the start point.
The rival then waits for 2 seconds before it can chase again.

To add a rival:

1. Click **+** in **Entities**.
2. Click **Rival**.
3. Change the look of the rival in **Character**, if necessary.

| Setting | Meaning |
| --- | --- |
| Moves | **Stand**: the rival stays at its start position. **Wander**: the rival walks to random tiles near its start position. **Patrol**: the rival walks along its patrol points. |
| Speed | The walk speed in tiles for each second. |
| Wander area | How many tiles the rival goes from its start position. |
| Patrol points | The tiles that the rival walks to, in order. After the last point, the rival goes back to the first point. |
| Chase the player | The rival runs to the player when it sees the player. |
| Sight | The distance in tiles at which the rival sees the player. |
| Chase speed | The run speed when the rival chases the player. |

A rival stops the chase when the player is far away, or when the rival cannot find a path to the player.
Rivals do not walk on water.

### Add patrol points

1. Select the rival.
2. Set **Moves** to **Patrol**.
3. Click **Pick points**.
4. Click the tiles in the scene, in the order that the rival walks.
5. Click **Done** or press **Esc**.

When you select a rival, the scene shows its areas:

- The red circle shows the sight.
- The blue square shows the wander area.
- The blue line shows the patrol points.

![A selected rival with its sight and wander area](../images/rival-editor.png)
