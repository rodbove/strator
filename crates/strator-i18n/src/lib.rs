use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{self, Display};
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

pub const FALLBACK: &str = "en";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Catalog {
    pub code: String,
    pub name: String,
    pub strings: BTreeMap<String, String>,
}

#[derive(Debug)]
pub enum CatalogError {
    Io(std::io::Error),
    Json(serde_json::Error),
    Invalid(String),
}

impl Display for CatalogError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CatalogError::Io(e) => write!(f, "{e}"),
            CatalogError::Json(e) => write!(f, "{e}"),
            CatalogError::Invalid(text) => f.write_str(text),
        }
    }
}

impl std::error::Error for CatalogError {}

impl Catalog {
    pub fn parse(text: &str) -> Result<Self, CatalogError> {
        let catalog: Catalog = serde_json::from_str(text).map_err(CatalogError::Json)?;
        if catalog.code.trim().is_empty() {
            return Err(CatalogError::Invalid("the language code is empty".into()));
        }
        if catalog.name.trim().is_empty() {
            return Err(CatalogError::Invalid("the language name is empty".into()));
        }
        Ok(catalog)
    }

    pub fn load(path: &Path) -> Result<Self, CatalogError> {
        Self::parse(&fs::read_to_string(path).map_err(CatalogError::Io)?)
    }

    pub fn missing_keys<'a>(&self, reference: &'a Catalog) -> Vec<&'a str> {
        reference
            .strings
            .keys()
            .filter(|key| !self.strings.contains_key(*key))
            .map(String::as_str)
            .collect()
    }

    pub fn mismatched_placeholders<'a>(&self, reference: &'a Catalog) -> Vec<&'a str> {
        reference
            .strings
            .iter()
            .filter(|(key, text)| {
                self.strings
                    .get(*key)
                    .is_some_and(|own| placeholders(own) != placeholders(text))
            })
            .map(|(key, _)| key.as_str())
            .collect()
    }
}

pub fn placeholders(text: &str) -> BTreeSet<&str> {
    let mut found = BTreeSet::new();
    let mut rest = text;
    while let Some(start) = rest.find('{') {
        let after = &rest[start + 1..];
        let Some(end) = after.find('}') else { break };
        let name = &after[..end];
        if !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            found.insert(name);
        }
        rest = &after[end + 1..];
    }
    found
}

pub fn fill(text: &str, args: &[(&str, &dyn Display)]) -> String {
    let mut out = text.to_string();
    for (name, value) in args {
        out = out.replace(&format!("{{{name}}}"), &value.to_string());
    }
    out
}

#[derive(Debug, Clone, Default)]
pub struct Translator {
    catalogs: Vec<Catalog>,
    current: usize,
}

impl Translator {
    pub fn new(catalogs: impl IntoIterator<Item = Catalog>) -> Self {
        let mut translator = Self::default();
        for catalog in catalogs {
            translator.add(catalog);
        }
        translator.select(FALLBACK);
        translator
    }

    pub fn add(&mut self, catalog: Catalog) {
        match self.catalogs.iter_mut().find(|c| c.code == catalog.code) {
            Some(existing) => existing.strings.extend(catalog.strings),
            None => self.catalogs.push(catalog),
        }
    }

    pub fn languages(&self) -> impl Iterator<Item = (&str, &str)> {
        self.catalogs
            .iter()
            .map(|c| (c.code.as_str(), c.name.as_str()))
    }

    pub fn current(&self) -> &str {
        self.catalogs
            .get(self.current)
            .map_or(FALLBACK, |c| c.code.as_str())
    }

    pub fn select(&mut self, code: &str) -> bool {
        let found = self.find(code).or_else(|| {
            code.split(['-', '_'])
                .next()
                .and_then(|base| self.find(base))
        });
        if let Some(index) = found {
            self.current = index;
        }
        found.is_some()
    }

    fn find(&self, code: &str) -> Option<usize> {
        self.catalogs
            .iter()
            .position(|c| c.code.eq_ignore_ascii_case(code))
            .or_else(|| {
                self.catalogs.iter().position(|c| {
                    c.code
                        .split(['-', '_'])
                        .next()
                        .is_some_and(|base| base.eq_ignore_ascii_case(code))
                })
            })
    }

    pub fn get(&self, key: &str) -> String {
        self.catalogs
            .get(self.current)
            .and_then(|c| c.strings.get(key))
            .or_else(|| {
                self.catalogs
                    .iter()
                    .find(|c| c.code == FALLBACK)
                    .and_then(|c| c.strings.get(key))
            })
            .cloned()
            .unwrap_or_else(|| key.to_string())
    }

    pub fn get_in(&self, code: &str, key: &str) -> String {
        let index = self.find(code).or_else(|| {
            code.split(['-', '_'])
                .next()
                .and_then(|base| self.find(base))
        });
        index
            .and_then(|i| self.catalogs[i].strings.get(key))
            .or_else(|| {
                self.catalogs
                    .iter()
                    .find(|c| c.code == FALLBACK)
                    .and_then(|c| c.strings.get(key))
            })
            .cloned()
            .unwrap_or_else(|| key.to_string())
    }

    pub fn format(&self, key: &str, args: &[(&str, &dyn Display)]) -> String {
        fill(&self.get(key), args)
    }
}

pub fn system_language() -> Option<String> {
    ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .filter_map(|var| std::env::var(var).ok())
        .find(|value| !value.is_empty() && value != "C" && value != "POSIX")
        .map(|value| {
            value
                .split(['.', '@'])
                .next()
                .unwrap_or_default()
                .replace('_', "-")
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn catalog(code: &str, pairs: &[(&str, &str)]) -> Catalog {
        Catalog {
            code: code.into(),
            name: code.into(),
            strings: pairs
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
        }
    }

    fn translator() -> Translator {
        Translator::new([
            catalog("en", &[("save", "Save"), ("hello", "Hello, {name}")]),
            catalog("pt-BR", &[("save", "Salvar")]),
        ])
    }

    #[test]
    fn starts_with_the_fallback_language() {
        assert_eq!(translator().current(), "en");
    }

    #[test]
    fn translates_with_the_selected_language() {
        let mut t = translator();
        assert!(t.select("pt-BR"));
        assert_eq!(t.get("save"), "Salvar");
    }

    #[test]
    fn falls_back_to_english_and_then_to_the_key() {
        let mut t = translator();
        t.select("pt-BR");
        assert_eq!(t.get("hello"), "Hello, {name}");
        assert_eq!(t.get("unknown"), "unknown");
    }

    #[test]
    fn matches_a_language_by_its_base_code() {
        let mut t = translator();
        assert!(t.select("pt"));
        assert_eq!(t.current(), "pt-BR");
        assert!(t.select("en_US"));
        assert_eq!(t.current(), "en");
        assert!(!t.select("fr"));
        assert_eq!(t.current(), "en");
    }

    #[test]
    fn translates_in_a_given_language() {
        let t = translator();
        assert_eq!(t.get_in("pt", "save"), "Salvar");
        assert_eq!(t.get_in("de", "save"), "Save");
        assert_eq!(t.get_in("pt-BR", "hello"), "Hello, {name}");
        assert_eq!(t.current(), "en");
    }

    #[test]
    fn fills_placeholders() {
        let t = translator();
        assert_eq!(t.format("hello", &[("name", &"Ana")]), "Hello, Ana");
    }

    #[test]
    fn merges_catalogs_with_the_same_code() {
        let mut t = translator();
        t.add(catalog("pt-BR", &[("hello", "Olá, {name}")]));
        t.select("pt-BR");
        assert_eq!(t.get("save"), "Salvar");
        assert_eq!(t.format("hello", &[("name", &1)]), "Olá, 1");
    }

    #[test]
    fn finds_placeholders() {
        let found: Vec<_> = placeholders("{a} and {b_2} but not {} or {x y}")
            .into_iter()
            .collect();
        assert_eq!(found, vec!["a", "b_2"]);
    }

    #[test]
    fn reports_missing_keys_and_placeholder_mismatches() {
        let en = catalog("en", &[("a", "A {x}"), ("b", "B")]);
        let pt = catalog("pt", &[("a", "A {y}")]);
        assert_eq!(pt.missing_keys(&en), vec!["b"]);
        assert_eq!(pt.mismatched_placeholders(&en), vec!["a"]);
    }

    #[test]
    fn rejects_a_catalog_without_a_code() {
        let text = r#"{"code": " ", "name": "X", "strings": {}}"#;
        assert!(Catalog::parse(text).is_err());
    }
}
