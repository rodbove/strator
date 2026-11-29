# Add a language

Strator keeps all of the editor text in language files.
A language file is a JSON file with a language code, a language name and a list of texts.

```json
{
  "code": "pt-BR",
  "name": "Português (Brasil)",
  "strings": {
    "save": "Salvar",
    "saved_scene": "Cena '{name}' salva"
  }
}
```

- `code` is the language code, for example `de`, `es` or `fr-CA`.
- `name` is the language name, in that language.
- `strings` maps each text key to its translation.
- Text in braces, for example `{name}`, is a placeholder.
  Strator replaces it with a value. Keep each placeholder in the translation.

## Translate for your own use

1. Copy [`apps/strator/locales/en.json`](https://github.com/rodbove/strator/blob/master/apps/strator/locales/en.json).
2. Change `code` and `name`.
3. Translate each value in `strings`. Do not change the keys.
4. Put the file in `~/.config/strator/locales/`, for example `~/.config/strator/locales/de.json`.
5. Start Strator. Select the language in the launcher.

When a text is missing, Strator shows the English text.
A file with the same `code` as a built-in language replaces those texts.

## Add a language to Strator

To ship a language with Strator, add it to the repository:

1. Add the file to `apps/strator/locales/`.
2. Add the file to the `BUILT_IN` list in `apps/strator/src/i18n.rs`.
3. Run the tests:

   ```sh
   cargo test -p strator
   ```

   The tests fail when the file does not have all of the keys of `en.json`,
   or when a placeholder is different.
4. Open a pull request.

## Add new text to the editor

When you add text to the editor code, do not write the text in the code:

1. Add a key and the English text to `en.json`.
2. Add the translation to each other built-in language file.
3. In the code, use `t("key")`.
   For text with values, use `tf("key", &[("name", &value)])`.

The tests fail when the code uses a key that is not in `en.json`,
or when `en.json` has a key that the code does not use.
