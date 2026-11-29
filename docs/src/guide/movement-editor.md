# The movement editor

The movement editor makes movements for 3D characters.
A movement is a short animation, for example a walk or a jump.

## Movements in a project

The **Library > Movements** list shows the movements of the project.

- Click **+** to make a movement.
  - **Blank movement** starts with no pose.
  - **Copy of a built-in** starts from a movement that Strator includes.
- Click a movement in the list to open it in the movement editor.

Strator includes these movements: Idle, Walk, Run, Jump, Fall, Land and Wave.
You cannot change a built-in movement. Make a copy, and then change the copy.

## The body

A 3D character has 11 body parts:

- Hips
  - Torso
    - Head
    - Left and right upper arm, each with a forearm
  - Left and right thigh, each with a lower leg

Each part turns around its joint.
When a part turns, the parts below it turn too.
For example, when you turn the torso, the head and the arms turn with it.

## Keys and the timeline

A movement is a list of keys. A key is a pose at a time.
Strator blends the poses between two keys.

The timeline is at the bottom of the window.

- Click **Play** or **Pause** to start or stop the movement.
- Click the timeline to move the playhead.
- Click a key (a diamond) to select it.
- Drag a key to change its time.
- Click **Add key** to add a key at the playhead. The new key keeps the pose that you see.
- Click **Delete key** to delete the selected key.
- Click **Copy key** to copy the pose of the selected key.
- Click **Paste key** to put the copied pose on the selected key.
  When no key is selected, Strator adds a new key with the copied pose at the playhead.
  You can paste into a different movement.

## Make a pose

1. Select a key.
2. Select a body part in **Body parts**.
3. Move the **Bend**, **Twist** and **Tilt** sliders.

The hips also have a **Height** slider. Use it to move the full body up or down.

These buttons help you make a pose:

| Button | Action |
| --- | --- |
| Reset part | Sets the angles of the body part to zero. |
| Copy to other side | Gives the same angles to the part on the other side of the body. |
| Mirror pose | Swaps the left and right sides of the key. |
| Reset pose | Sets all the angles of the key to zero. |

Drag the preview to turn the character.

## Movement settings

| Setting | Meaning |
| --- | --- |
| Name | The name in the lists. |
| Length | The length of the movement in seconds. |
| Loop | When on, the movement plays again from the start. When off, the movement stops on the last key. |

Use **Loop** for idle, walk, run and fall. Do not use it for jump and land.

## Give movements to a character

A character has one movement for each state: Idle, Walk, Run, Jump, Fall and Land.
At the start, each state uses the built-in movement with the same name.

You can change the movements in two places:

- In the **Inspector**, when a character entity is selected.
- In the **Character library** window, for a saved character.

For each state, select a movement in the list.
In the **Character library** window, click **▶** to show the movement in the character preview.
Click **✏** to open a project movement in the movement editor.

### Custom movements

Click **+** in the **Movements** title to add a custom movement.
A custom movement has a name and a movement, for example "Wave hello".
Strator keeps custom movements with the character, so that game logic can use them later.

When you add a saved character to the scene, the entity gets the movements of the saved character.
