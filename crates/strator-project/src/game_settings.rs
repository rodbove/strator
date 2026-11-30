use serde::{Deserialize, Serialize};

use crate::{Align, Translations};

pub const RESOLUTIONS: [[u32; 2]; 6] = [
    [1280, 720],
    [1366, 768],
    [1600, 900],
    [1920, 1080],
    [2560, 1440],
    [3840, 2160],
];
pub const MIN_TEXT_SCALE: f32 = 0.75;
pub const MAX_TEXT_SCALE: f32 = 1.5;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Quality {
    Low,
    Medium,
    #[default]
    High,
}

impl Quality {
    pub const ALL: [Quality; 3] = [Quality::Low, Quality::Medium, Quality::High];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GameKey {
    Escape,
    Tab,
    P,
    M,
    F1,
    F10,
}

impl GameKey {
    pub const ALL: [GameKey; 6] = [
        GameKey::Escape,
        GameKey::Tab,
        GameKey::P,
        GameKey::M,
        GameKey::F1,
        GameKey::F10,
    ];

    pub fn label(self) -> &'static str {
        match self {
            GameKey::Escape => "Esc",
            GameKey::Tab => "Tab",
            GameKey::P => "P",
            GameKey::M => "M",
            GameKey::F1 => "F1",
            GameKey::F10 => "F10",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PlayerOptions {
    pub resolution: [u32; 2],
    pub fullscreen: bool,
    pub vsync: bool,
    pub graphics: Quality,
    pub text_scale: f32,
    pub master_volume: f32,
    pub music_volume: f32,
    pub effects_volume: f32,
    pub language: String,
}

impl Default for PlayerOptions {
    fn default() -> Self {
        Self {
            resolution: [1280, 720],
            fullscreen: false,
            vsync: true,
            graphics: Quality::High,
            text_scale: 1.0,
            master_volume: 1.0,
            music_volume: 0.8,
            effects_volume: 0.8,
            language: String::new(),
        }
    }
}

impl PlayerOptions {
    pub fn clamp(&mut self) {
        self.text_scale = self.text_scale.clamp(MIN_TEXT_SCALE, MAX_TEXT_SCALE);
        for volume in [
            &mut self.master_volume,
            &mut self.music_volume,
            &mut self.effects_volume,
        ] {
            *volume = volume.clamp(0.0, 1.0);
        }
        self.resolution = [self.resolution[0].max(320), self.resolution[1].max(240)];
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShownSettings {
    pub resolution: bool,
    pub fullscreen: bool,
    pub vsync: bool,
    pub graphics: bool,
    pub text_scale: bool,
    pub master_volume: bool,
    pub music_volume: bool,
    pub effects_volume: bool,
    pub language: bool,
}

impl Default for ShownSettings {
    fn default() -> Self {
        Self {
            resolution: true,
            fullscreen: true,
            vsync: true,
            graphics: true,
            text_scale: true,
            master_volume: true,
            music_volume: true,
            effects_volume: true,
            language: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SettingsStyle {
    pub title: String,
    #[serde(skip_serializing_if = "Translations::is_empty")]
    pub title_translations: Translations,
    pub backdrop: [u8; 3],
    pub panel: [u8; 3],
    pub text: [u8; 3],
    pub accent: [u8; 3],
    pub text_size: f32,
    pub align: Align,
}

impl Default for SettingsStyle {
    fn default() -> Self {
        Self {
            title: "Settings".into(),
            title_translations: Translations::new(),
            backdrop: [18, 20, 26],
            panel: [34, 38, 48],
            text: [235, 238, 245],
            accent: [70, 110, 190],
            text_size: 20.0,
            align: Align::Center,
        }
    }
}

impl SettingsStyle {
    pub fn shown_title(&self, language: Option<&str>) -> &str {
        language
            .and_then(|code| self.title_translations.get(code))
            .filter(|t| !t.trim().is_empty())
            .unwrap_or(&self.title)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct InGameSettings {
    pub enabled: bool,
    pub keys: Vec<GameKey>,
}

impl Default for InGameSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            keys: vec![GameKey::Escape],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameLanguage {
    pub code: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GameSettings {
    pub languages: Vec<GameLanguage>,
    pub shown: ShownSettings,
    pub defaults: PlayerOptions,
    pub style: SettingsStyle,
    pub in_game: InGameSettings,
}

impl Default for GameSettings {
    fn default() -> Self {
        Self {
            languages: vec![GameLanguage {
                code: "en".into(),
                name: "English".into(),
            }],
            shown: ShownSettings::default(),
            defaults: PlayerOptions::default(),
            style: SettingsStyle::default(),
            in_game: InGameSettings::default(),
        }
    }
}

impl GameSettings {
    pub fn primary_language(&self) -> &str {
        self.languages.first().map_or("en", |l| l.code.as_str())
    }

    pub fn language_for(&self, player: &PlayerOptions) -> Option<String> {
        self.languages
            .iter()
            .skip(1)
            .find(|l| l.code == player.language)
            .map(|l| l.code.clone())
    }

    pub fn add_language(&mut self, code: &str, name: &str) -> bool {
        let code = code.trim();
        if code.is_empty() || self.languages.iter().any(|l| l.code == code) {
            return false;
        }
        let name = match name.trim() {
            "" => code,
            trimmed => trimmed,
        };
        self.languages.push(GameLanguage {
            code: code.to_string(),
            name: name.to_string(),
        });
        true
    }

    pub(crate) fn forget_language(&mut self, code: &str) {
        self.languages.retain(|l| l.code != code);
        self.style.title_translations.remove(code);
        if self.defaults.language == code {
            self.defaults.language.clear();
        }
    }

    pub fn opens_with(&self, key: GameKey) -> bool {
        self.in_game.enabled && self.in_game.keys.contains(&key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_values_in_range() {
        let mut player = PlayerOptions {
            text_scale: 9.0,
            master_volume: -1.0,
            music_volume: 2.0,
            resolution: [1, 1],
            ..PlayerOptions::default()
        };
        player.clamp();
        assert_eq!(player.text_scale, MAX_TEXT_SCALE);
        assert_eq!(player.master_volume, 0.0);
        assert_eq!(player.music_volume, 1.0);
        assert_eq!(player.resolution, [320, 240]);
    }

    #[test]
    fn adds_unique_languages() {
        let mut settings = GameSettings::default();
        assert!(settings.add_language("pt-BR", "Português"));
        assert!(!settings.add_language("pt-BR", "Again"));
        assert!(!settings.add_language(" ", "Empty"));
        assert!(settings.add_language("fr", ""));
        assert_eq!(settings.languages[2].name, "fr");
        assert_eq!(settings.primary_language(), "en");
    }

    #[test]
    fn picks_the_player_language() {
        let mut settings = GameSettings::default();
        settings.add_language("pt-BR", "Português");
        let mut player = PlayerOptions::default();
        assert_eq!(settings.language_for(&player), None);
        player.language = "pt-BR".into();
        assert_eq!(settings.language_for(&player).as_deref(), Some("pt-BR"));
        player.language = "en".into();
        assert_eq!(settings.language_for(&player), None);
        player.language = "de".into();
        assert_eq!(settings.language_for(&player), None);
    }

    #[test]
    fn forgets_a_language() {
        let mut settings = GameSettings::default();
        settings.add_language("pt-BR", "Português");
        settings.defaults.language = "pt-BR".into();
        settings
            .style
            .title_translations
            .insert("pt-BR".into(), "Opções".into());
        settings.forget_language("pt-BR");
        assert_eq!(settings.languages.len(), 1);
        assert!(settings.defaults.language.is_empty());
        assert_eq!(settings.style.shown_title(Some("pt-BR")), "Settings");
    }

    #[test]
    fn opens_with_the_selected_keys() {
        let mut settings = GameSettings::default();
        assert!(settings.opens_with(GameKey::Escape));
        assert!(!settings.opens_with(GameKey::P));
        settings.in_game.enabled = false;
        assert!(!settings.opens_with(GameKey::Escape));
    }

    #[test]
    fn old_files_load_with_defaults() {
        let settings: GameSettings = serde_json::from_str("{}").unwrap();
        assert_eq!(settings, GameSettings::default());
        let player: PlayerOptions = serde_json::from_str(r#"{"vsync": false}"#).unwrap();
        assert!(!player.vsync);
        assert_eq!(player.text_scale, 1.0);
    }
}
