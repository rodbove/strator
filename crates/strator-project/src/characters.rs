use serde::{Deserialize, Serialize};
use strator_library::character::CharacterLook;

pub const CHARACTERS_FILE: &str = "characters.json";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SavedCharacter {
    pub id: u64,
    pub name: String,
    pub look: CharacterLook,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CharacterLibrary {
    pub characters: Vec<SavedCharacter>,
}

impl CharacterLibrary {
    pub fn add(&mut self, name: &str, look: CharacterLook) -> u64 {
        let id = self.characters.iter().map(|c| c.id).max().unwrap_or(0) + 1;
        let name = self.unique_name(name);
        self.characters.push(SavedCharacter { id, name, look });
        id
    }

    pub fn get(&self, id: u64) -> Option<&SavedCharacter> {
        self.characters.iter().find(|c| c.id == id)
    }

    pub fn get_mut(&mut self, id: u64) -> Option<&mut SavedCharacter> {
        self.characters.iter_mut().find(|c| c.id == id)
    }

    pub fn remove(&mut self, id: u64) -> Option<SavedCharacter> {
        let index = self.characters.iter().position(|c| c.id == id)?;
        Some(self.characters.remove(index))
    }

    pub fn unique_name(&self, base: &str) -> String {
        let base = match base.trim() {
            "" => "Character",
            trimmed => trimmed,
        };
        let taken = |name: &str| self.characters.iter().any(|c| c.name == name);
        if !taken(base) {
            return base.to_string();
        }
        (2..)
            .map(|n| format!("{base} {n}"))
            .find(|name| !taken(name))
            .unwrap_or_else(|| base.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gives_unique_ids_and_names() {
        let mut library = CharacterLibrary::default();
        let a = library.add("Hero", CharacterLook::default());
        let b = library.add("Hero", CharacterLook::random(7));
        assert_ne!(a, b);
        assert_eq!(library.get(b).unwrap().name, "Hero 2");
    }

    #[test]
    fn uses_a_default_name_for_blank_input() {
        let mut library = CharacterLibrary::default();
        let id = library.add("  ", CharacterLook::default());
        assert_eq!(library.get(id).unwrap().name, "Character");
    }

    #[test]
    fn removes_characters() {
        let mut library = CharacterLibrary::default();
        let id = library.add("Hero", CharacterLook::default());
        assert!(library.remove(id).is_some());
        assert!(library.get(id).is_none());
        assert!(library.remove(id).is_none());
    }
}
