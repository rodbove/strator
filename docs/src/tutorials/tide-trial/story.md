# 5. Tell the story

In this part, you add story messages with triggers.
A trigger is an invisible area. It shows a message when the player walks into it.

## The start message

1. Click **+** in **Entities**, then click **Trigger**.
2. Put the trigger on the player. Set **Size** to `2`, `2`, `2`.
3. Name it `Start`.
4. Set **Speaker** to `Village Elder`.
5. Type the text:
   "The tide is out, Mara. Find supplies on the island, then light the signal tower before the water comes back. Stay away from the others."
6. Keep **Pause the game** on. The player reads the text before the game starts.

![The start trigger in the editor](../../images/tide/trigger.png)

## Messages on the way

Add two triggers that do not pause the game:

| Name | Place | Text |
| --- | --- | --- |
| Bell Rock | Across the dirt path, before the Bell Rock | "The Bell Rock. Supplies lie near it, but the others want them too." |
| Hill | Across the path, at the foot of the hill | "The signal tower is at the top of the hill." |

For each trigger, set **Pause the game** to off.
The message then closes after a short time, and the player can continue to move.

## Pickup messages

Each water flask can show a message too.

1. Select a water flask.
2. Type the text: "Fresh water. You feel stronger."
3. Set **Pause the game** to off.

![The start message during play](../../images/tide/play.png)

Next: [Make the screens](screens.md).
