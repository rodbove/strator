use std::fmt::Display;
use std::fs;
use std::path::PathBuf;
use std::sync::{LazyLock, RwLock};

use serde::{Deserialize, Serialize};
use strator_i18n::{Catalog, Translator};
use strator_library::character::Part;
use strator_library::model::Bone;
use strator_library::motion::Slot;
use strator_project::{EntityKind, Movement, TileMaterial};

use crate::recent::config_dir;

pub const BUILT_IN: [&str; 2] = [
    include_str!("../locales/en.json"),
    include_str!("../locales/pt-BR.json"),
];

static TRANSLATOR: LazyLock<RwLock<Translator>> = LazyLock::new(|| {
    RwLock::new(Translator::new(
        BUILT_IN.iter().filter_map(|text| Catalog::parse(text).ok()),
    ))
});

#[derive(Debug, Default, Serialize, Deserialize)]
struct Settings {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    language: Option<String>,
}

fn settings_path() -> Option<PathBuf> {
    config_dir().map(|dir| dir.join("settings.json"))
}

pub fn user_locales_dir() -> Option<PathBuf> {
    config_dir().map(|dir| dir.join("locales"))
}

pub fn init() {
    let mut translator = TRANSLATOR.write().unwrap_or_else(|e| e.into_inner());
    if let Some(dir) = user_locales_dir()
        && let Ok(entries) = fs::read_dir(&dir)
    {
        let mut paths: Vec<PathBuf> = entries
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().is_some_and(|ext| ext == "json"))
            .collect();
        paths.sort();
        for path in paths {
            match Catalog::load(&path) {
                Ok(catalog) => translator.add(catalog),
                Err(e) => bevy::log::warn!("cannot load language file {}: {e}", path.display()),
            }
        }
    }
    let saved = settings_path()
        .and_then(|path| fs::read_to_string(path).ok())
        .and_then(|text| serde_json::from_str::<Settings>(&text).ok())
        .and_then(|settings| settings.language);
    if let Some(code) = saved.or_else(strator_i18n::system_language) {
        translator.select(&code);
    }
}

pub fn t(key: &str) -> String {
    TRANSLATOR
        .read()
        .map_or_else(|_| key.to_string(), |tr| tr.get(key))
}

pub fn tf(key: &str, args: &[(&str, &dyn Display)]) -> String {
    TRANSLATOR
        .read()
        .map_or_else(|_| key.to_string(), |tr| tr.format(key, args))
}

pub fn t_in(code: &str, key: &str) -> String {
    TRANSLATOR
        .read()
        .map_or_else(|_| key.to_string(), |tr| tr.get_in(code, key))
}

pub fn languages() -> Vec<(String, String)> {
    TRANSLATOR.read().map_or_else(
        |_| Vec::new(),
        |tr| {
            tr.languages()
                .map(|(code, name)| (code.to_string(), name.to_string()))
                .collect()
        },
    )
}

pub fn current() -> String {
    TRANSLATOR.read().map_or_else(
        |_| strator_i18n::FALLBACK.to_string(),
        |tr| tr.current().to_string(),
    )
}

pub fn select(code: &str) {
    if let Ok(mut tr) = TRANSLATOR.write() {
        tr.select(code);
    }
    let Some(path) = settings_path() else { return };
    if let Some(dir) = path.parent() {
        let _ = fs::create_dir_all(dir);
    }
    let settings = Settings {
        language: Some(code.to_string()),
    };
    if let Ok(text) = serde_json::to_string_pretty(&settings) {
        let _ = fs::write(path, text);
    }
}

fn part_id(part: Part) -> &'static str {
    match part {
        Part::Body => "body",
        Part::Hair => "hair",
        Part::Top => "top",
        Part::Bottom => "bottom",
        Part::Shoes => "shoes",
    }
}

pub fn part(part: Part) -> String {
    t(&format!("part_{}", part_id(part)))
}

pub fn style(part: Part, style: u8) -> String {
    t(&format!("style_{}_{style}", part_id(part)))
}

pub fn material(material: TileMaterial) -> String {
    let index = TileMaterial::ALL
        .iter()
        .position(|m| *m == material)
        .unwrap_or_default();
    t(&format!("material_{index}"))
}

pub fn movement(movement: Movement) -> String {
    let index = Movement::ALL
        .iter()
        .position(|m| *m == movement)
        .unwrap_or_default();
    t(&format!("movement_{index}"))
}

pub fn bone(bone: Bone) -> String {
    t(&format!("bone_{}", bone.id()))
}

pub fn slot(slot: Slot) -> String {
    t(&format!("slot_{}", slot.id()))
}

pub fn builtin_motion(id: &str) -> String {
    t(&format!("motion_{id}"))
}

pub fn kind(kind: &EntityKind) -> String {
    t(match kind {
        EntityKind::Block => "block",
        EntityKind::Decor => "decor",
        EntityKind::Player(_) => "player",
    })
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::path::Path;

    use strator_library::character::STYLE_COUNT;
    use strator_library::motion;

    use super::*;

    fn catalogs() -> Vec<Catalog> {
        BUILT_IN
            .iter()
            .map(|text| Catalog::parse(text).expect("built-in language file is valid"))
            .collect()
    }

    fn source_files(dir: &Path, out: &mut Vec<PathBuf>) {
        for entry in fs::read_dir(dir).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                source_files(&path, out);
            } else if path.extension().is_some_and(|e| e == "rs") {
                out.push(path);
            }
        }
    }

    fn used_keys() -> BTreeSet<String> {
        let mut files = Vec::new();
        source_files(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("src").as_path(),
            &mut files,
        );
        let mut keys = BTreeSet::new();
        for file in files {
            let text = fs::read_to_string(file).unwrap();
            for (index, _) in text.match_indices("t_in(") {
                let rest = &text[index + 5..];
                let Some(comma) = rest.find(',') else {
                    continue;
                };
                let Some(rest) = rest[comma + 1..].trim_start().strip_prefix('"') else {
                    continue;
                };
                let key: String = rest
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                    .collect();
                if !key.is_empty() && rest[key.len()..].starts_with('"') {
                    keys.insert(key);
                }
            }
            for marker in ["t(", "tf("] {
                for (index, _) in text.match_indices(marker) {
                    let before = text[..index].chars().last();
                    if before.is_some_and(|c| c.is_alphanumeric() || c == '_') {
                        continue;
                    }
                    let Some(rest) = text[index + marker.len()..].trim_start().strip_prefix('"')
                    else {
                        continue;
                    };
                    let key: String = rest
                        .chars()
                        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                        .collect();
                    if !key.is_empty() && rest[key.len()..].starts_with('"') {
                        keys.insert(key);
                    }
                }
            }
        }
        for part in Part::ALL {
            keys.insert(format!("part_{}", part_id(part)));
            for style in 0..STYLE_COUNT {
                keys.insert(format!("style_{}_{style}", part_id(part)));
            }
        }
        for index in 0..TileMaterial::ALL.len() {
            keys.insert(format!("material_{index}"));
        }
        for index in 0..Movement::ALL.len() {
            keys.insert(format!("movement_{index}"));
        }
        for bone in Bone::ALL {
            keys.insert(format!("bone_{}", bone.id()));
        }
        for slot in Slot::ALL {
            keys.insert(format!("slot_{}", slot.id()));
        }
        for (id, _) in motion::builtins() {
            keys.insert(format!("motion_{id}"));
        }
        keys
    }

    #[test]
    fn english_has_every_key_the_program_uses() {
        let english = &catalogs()[0];
        let missing: Vec<_> = used_keys()
            .into_iter()
            .filter(|key| !english.strings.contains_key(key))
            .collect();
        assert!(missing.is_empty(), "missing in en.json: {missing:?}");
    }

    #[test]
    fn english_has_no_unused_keys() {
        let used = used_keys();
        let unused: Vec<_> = catalogs()[0]
            .strings
            .keys()
            .filter(|key| !used.contains(*key))
            .cloned()
            .collect();
        assert!(unused.is_empty(), "unused in en.json: {unused:?}");
    }

    #[test]
    fn every_language_is_complete() {
        let all = catalogs();
        let english = &all[0];
        for catalog in &all[1..] {
            assert!(
                catalog.missing_keys(english).is_empty(),
                "{} misses {:?}",
                catalog.code,
                catalog.missing_keys(english)
            );
            assert!(
                catalog.mismatched_placeholders(english).is_empty(),
                "{} has wrong placeholders in {:?}",
                catalog.code,
                catalog.mismatched_placeholders(english)
            );
        }
    }
}
