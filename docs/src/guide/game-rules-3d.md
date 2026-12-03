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
When a rival touches the player, the player loses hearts (see [Health](#health)).
When health is off, the player goes back to the start point.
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
| Damage | How many hearts the player loses when the rival touches the player. |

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

## Game rules

Each scene has its own game rules.
To see the game rules, click an empty area of the scene.
The rules show in the right panel, below the scene settings.

![The game rules of a scene](../images/game-rules.png)

### Health

**Health** is the number of hearts of the player.
Set **Health** to 0 to turn health off.

- When a rival touches the player, the player loses hearts and is pushed back.
- For a short time after a hit, the player blinks and rivals cannot hurt the player.
- A pickup with **Heal** above 0 gives hearts back. The player cannot have more hearts than **Health**.
- When the player has no hearts, the player loses.

### Time limit

**Time limit** is a number of seconds.
When the time ends, the player loses.
Set **Time limit** to 0 to turn the time limit off.

### Goals

The player wins when all goals are done.
A scene with no goals has no win.

1. Click **Add goal**.
2. Select the goal type.
3. Set the goal values.

| Goal | Done when |
| --- | --- |
| Collect | The player has the number of items. |
| Reach | The player touches the selected entity. |
| Survive | The player stays alive for the number of seconds. |

When you delete an entity, Strator removes the **Reach** goals for that entity.

### The game panel

During play, the game panel shows the hearts, the time left, the goals and the items.
A box with a fill shows a goal that is done.

![The game panel during play](../images/game-hud.png)

### Win and lose screens

When the player wins or loses, the game shows an end screen.
To make your own end screens:

1. Click **Startup screens**.
2. Click **+ Win** or **+ Lose**.
3. Edit the screen like a menu screen.

The new screen has three buttons: **Play again**, **Main menu** and **Quit**.
A button with the **Go to the menu** action shows the menu screen.

When the project has no end screen, the game shows a small panel with **Play again** and **Stop play test**.
Press **R** during play to start the scene again.

## Story messages

A message shows a text in a box at the bottom of the game.
A message can have a speaker name and a translation for each game language.

| Setting | Meaning |
| --- | --- |
| Speaker | An optional name that shows above the text. |
| Text | The text of the message. |
| Text (language) | The translation of the text. An empty translation shows the main text. |
| Pause the game | The game stops until the player presses **Space**, **Enter** or **E**, or clicks. When off, the message closes after a short time and the game continues. |

When the text is still typing, the first press shows all of the text.
The next press closes the message.
When more than one message is ready, the messages show one after the other.

### Triggers

A trigger is an invisible area.
When the player walks into the area, the trigger shows its message.

1. Click **+** in **Entities**.
2. Click **Trigger**.
3. Move the trigger and change its size.
4. Write the text.

Set **Only once** to show the message only the first time.
Put a trigger on the player start point to show a message when the scene starts.

In the editor, a trigger shows as a purple outline.
During play, the trigger is not visible.

![A selected trigger in the editor](../images/trigger-editor.png)

![A story message during play](../images/story-message.png)

### Pickup messages

A pickup can also have a message.
The message shows when the player takes the pickup.
Leave the text empty for no message.

## Doors and scenes

A door takes the player from one scene to a different scene, or to a different place in the same scene.
Use doors for levels, for the rooms of a house, or for paths between areas.

A door is an invisible area, like a trigger.
To show a door, put a box or a model at the same place.

### Add a door

1. Click **+** in **Entities**.
2. Click **Door**.
3. Move the door and change its size.
4. In **Go to scene**, select the target scene.
5. In **Arrival**, select an arrival point of the target scene.

| Setting | Meaning |
| --- | --- |
| Go to scene | The scene that the door opens. It can be the same scene. |
| Arrival | The arrival point in the target scene. When empty, the player starts at the player position of that scene. |
| Open by | **Walk in**: the door opens when the player walks into it. **Press E**: the player stands in the door area and presses **E**. A hint shows the name of the door. |
| Keep | What the player keeps. See [What the player keeps](#what-the-player-keeps). |

When the player arrives inside a **Walk in** door, the door does not open.
The player must walk out of the area and walk in again.

![A door in the editor](../images/door-editor.png)

### Add an arrival point

An arrival point is a place where the player appears.
The name of the arrival point is the name that doors use.

1. Open the target scene.
2. Click **+** in **Entities**, then click **Arrival point**.
3. Move the point to the place where the player appears.
4. Type a name, for example `Front door`.

For a door that leads back, put the arrival point next to the door, not in it.

### The player goes through the door

The player goes through the door with the same character, movements and speed.
The target scene does not need a player.
When the target scene has a player, the traveling player takes its place.

When the door has no arrival point, the player appears:

1. At the player position of the target scene, if it has a player.
2. Else, at the first arrival point of the target scene.
3. Else, at the center of the scene.

To play a scene with no player directly with **F5**, add a player to it.

### What the player keeps

| Keep | Items, hearts and time | The target scene |
| --- | --- | --- |
| Everything | The player keeps them. | The scene stays as the player left it. Taken pickups do not come back, and **Only once** triggers do not show again. |
| Player only | The player keeps them. | The scene starts again. |
| Nothing | All start again. | The scene starts again. |

The game rules of the target scene apply after the door.
When the target scene has less **Health**, the hearts become less.
A **Reach** goal counts only the entities of the current scene.

![The player in a room after a door with Press E](../images/door-play.png)

When you rename a scene, Strator changes the doors that open it.
When you delete a scene, its doors show a warning.
