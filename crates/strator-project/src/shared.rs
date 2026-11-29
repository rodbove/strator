use std::fs;
use std::path::{Path, PathBuf};

use crate::error::invalid;
use crate::project::{copy_image, is_image_ext, list_files, read_json_or_default, write_json};
use crate::{CHARACTERS_FILE, CharacterLibrary, MOTIONS_FILE, MotionLibrary, ProjectError};

const ASSETS_DIR: &str = "assets";

#[derive(Debug, Clone)]
pub struct SharedLibrary {
    root: PathBuf,
}

impl SharedLibrary {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn load_characters(&self) -> Result<CharacterLibrary, ProjectError> {
        read_json_or_default(&self.root.join(CHARACTERS_FILE))
    }

    pub fn save_characters(&self, library: &CharacterLibrary) -> Result<(), ProjectError> {
        fs::create_dir_all(&self.root)?;
        write_json(&self.root.join(CHARACTERS_FILE), library)
    }

    pub fn load_motions(&self) -> Result<MotionLibrary, ProjectError> {
        read_json_or_default(&self.root.join(MOTIONS_FILE))
    }

    pub fn save_motions(&self, library: &MotionLibrary) -> Result<(), ProjectError> {
        fs::create_dir_all(&self.root)?;
        write_json(&self.root.join(MOTIONS_FILE), library)
    }

    pub fn assets(&self) -> Result<Vec<String>, ProjectError> {
        let dir = self.root.join(ASSETS_DIR);
        if !dir.exists() {
            return Ok(Vec::new());
        }
        let mut names = list_files(&dir, is_image_ext)?;
        names.sort_by_key(|n| n.to_lowercase());
        Ok(names)
    }

    pub fn asset_path(&self, name: &str) -> PathBuf {
        self.root.join(ASSETS_DIR).join(name)
    }

    pub fn add_asset(&self, source: &Path) -> Result<String, ProjectError> {
        copy_image(&self.root.join(ASSETS_DIR), source)
    }

    pub fn remove_asset(&self, name: &str) -> Result<(), ProjectError> {
        if name.contains(['/', '\\']) || name.starts_with('.') {
            return Err(invalid("invalid asset name"));
        }
        fs::remove_file(self.asset_path(name))?;
        Ok(())
    }
}

pub fn copy_character(
    from: (&CharacterLibrary, &MotionLibrary),
    id: u64,
    to: (&mut CharacterLibrary, &mut MotionLibrary),
) -> Option<u64> {
    let character = from.0.get(id)?;
    let motions = from.1.copy_set_into(&character.motions, to.1);
    Some(to.0.add_with_motions(&character.name, character.look, motions))
}

#[cfg(test)]
mod tests {
    use strator_library::character::CharacterLook;
    use strator_library::motion::{self, MotionRef, Slot};

    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("strator-shared-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn empty_library_has_nothing() {
        let shared = SharedLibrary::new(temp_dir("empty"));
        assert!(shared.load_characters().unwrap().characters.is_empty());
        assert!(shared.load_motions().unwrap().motions.is_empty());
        assert!(shared.assets().unwrap().is_empty());
    }

    #[test]
    fn exports_a_character_with_its_motions() {
        let dir = temp_dir("export");
        let shared = SharedLibrary::new(&dir);
        let mut project_motions = MotionLibrary::default();
        let id = project_motions.add(motion::builtin("run").unwrap().clone());
        let mut project_characters = CharacterLibrary::default();
        let hero = project_characters.add("Hero", CharacterLook::default());
        project_characters
            .get_mut(hero)
            .unwrap()
            .motions
            .slots
            .insert(Slot::Walk, MotionRef::Project(id));

        let mut characters = shared.load_characters().unwrap();
        let mut motions = shared.load_motions().unwrap();
        let copied = copy_character(
            (&project_characters, &project_motions),
            hero,
            (&mut characters, &mut motions),
        )
        .unwrap();
        shared.save_characters(&characters).unwrap();
        shared.save_motions(&motions).unwrap();

        let characters = shared.load_characters().unwrap();
        let motions = shared.load_motions().unwrap();
        let character = characters.get(copied).unwrap();
        let MotionRef::Project(walk) = character.motions.get(Slot::Walk) else {
            panic!("walk stays a project motion");
        };
        assert_eq!(motions.get(walk).unwrap().name, "Run");
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn copies_assets() {
        let dir = temp_dir("assets");
        let shared = SharedLibrary::new(dir.join("library"));
        fs::create_dir_all(&dir).unwrap();
        let source = dir.join("tree.png");
        fs::write(&source, b"png").unwrap();
        assert_eq!(shared.add_asset(&source).unwrap(), "tree.png");
        assert_eq!(shared.add_asset(&source).unwrap(), "tree-2.png");
        assert_eq!(shared.assets().unwrap(), vec!["tree-2.png", "tree.png"]);
        assert!(shared.add_asset(&dir.join("notes.txt")).is_err());
        shared.remove_asset("tree-2.png").unwrap();
        assert!(shared.remove_asset("../tree.png").is_err());
        assert_eq!(shared.assets().unwrap(), vec!["tree.png"]);
        let _ = fs::remove_dir_all(dir);
    }
}
