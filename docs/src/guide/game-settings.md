# Game settings

The settings screen lets the player change how the game looks and sounds.
You select which settings show. Strator makes the layout of the screen.

![The settings screen in play mode](../images/game-settings.png)

## The settings

| Setting | Result |
| --- | --- |
| Resolution | The window size. The value has no effect in full screen. |
| Full screen | Shows the game in full screen. |
| VSync | Syncs the frames with the screen. |
| Graphics quality | **Low**: no shadows and no anti-aliasing. **Medium**: shadows and anti-aliasing. **High**: sharper shadows. |
| Text size | Makes the texts of the startup screens and the settings screen larger or smaller. |
| Master volume, music volume, effects volume | Strator keeps these values. Strator games have no sound yet, so the values have no effect. |
| Language | Selects the language of the game texts. This setting shows only when the game has two or more languages. |

**Reset to defaults** sets all values back to the default values. The language does not change.

## Edit the settings screen

1. Click **Startup screens** in the toolbar.
2. Click **Settings** at the top of the editor.
3. Use the sections in the right panel.

![The settings screen in the editor](../images/settings-editor.png)

| Section | Content |
| --- | --- |
| Settings to show | Select the settings that the player can change. |
| Default values | The values when the game starts. |
| Style | The title, the colors, the text size and the position of the panel. |
| In game | The keys that open the settings during the game. |
| Game languages | The languages of the game. See [Translate the game](#translate-the-game). |

The canvas shows a preview of the screen with the default values.

## Open the settings from the menu

1. Select the menu screen.
2. Select a button.
3. Set **On click** to **Open the settings**.

A new menu screen has a **Settings** button.
In the settings screen, **Back** goes back to the menu. **Esc** also goes back.

## Open the settings during the game

In the **In game** section:

1. Select **Open the settings during the game**.
2. Select the keys that open the settings. The default key is **Esc**.

The game pauses while the settings are open.
Press the key again or click **Resume** to continue.
**Main menu** goes back to the menu screen. The button shows only when the project has a menu.

In play test, **Stop play test** goes back to the editor.
**F6** always stops play test.
**Esc** stops play test only when **Esc** does not open the settings.

## Translate the game

The first language in **Game languages** is the primary language.
The texts that you type in the editor use the primary language.

To add a language:

1. Type a name, for example `Português`.
2. Type a code, for example `pt-BR`.
3. Click **Add language**.

To translate the texts:

1. Select the language in **Text language**, at the top of the startup screens editor.
2. Select a text or a button.
3. Type the translation. The field shows the primary text as a hint.

A text with no translation shows the primary text.
The settings labels, for example **Resolution**, use the Strator translation for the language, when Strator has one.
Other languages show the English labels.

To remove a language, click **x** next to it. Strator also removes the translations of that language.
