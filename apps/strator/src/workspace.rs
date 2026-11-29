use std::path::Path;

use bevy::prelude::*;
use serde::Serialize;
use serde::de::DeserializeOwned;
use strator_library::character::{CharacterLook, Part};
use strator_project::{CharacterLibrary, Project, ProjectError};

use crate::history::History;
use crate::i18n::{t, tf};
use crate::images::ImageCache;
use crate::view::UiArea;

pub trait SceneDoc:
    Clone + PartialEq + Default + Serialize + DeserializeOwned + Send + Sync + 'static
{
    type Tool: Copy + Eq + Default + Send + Sync + 'static;

    fn contains(&self, id: u64) -> bool;
    fn next_id(&self) -> u64;
    fn character(&self, id: u64) -> Option<CharacterLook>;
    fn set_character(&mut self, id: u64, look: Option<CharacterLook>);
    fn has_character_slot(&self, id: u64) -> bool;

    fn make_character(&mut self, id: u64) {
        self.set_character(id, Some(CharacterLook::default()));
    }

    fn uses_sprite(&self, _asset: &str) -> bool {
        false
    }

    fn clear_sprite(&mut self, _asset: &str) {}
}

#[derive(Debug, Clone)]
pub enum Dialog {
    NewScene {
        name: String,
        error: Option<String>,
    },
    RenameScene {
        from: String,
        name: String,
        error: Option<String>,
    },
    DeleteScene {
        name: String,
    },
    DeleteAsset {
        name: String,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LookTarget {
    Draft,
    Saved(u64),
    Entity(u64),
}

#[derive(Debug, Clone)]
pub struct Status {
    pub text: String,
    pub error: bool,
}

#[derive(Resource)]
pub struct Workspace<S: SceneDoc> {
    pub project: Project,
    pub scenes: Vec<String>,
    pub assets: Vec<String>,
    pub current: Option<String>,
    pub scene: S,
    saved: S,
    history: History<S>,
    pub selected: Option<u64>,
    pub tool: S::Tool,
    pub snap: bool,
    pub status: Option<Status>,
    pub dialog: Option<Dialog>,
    pub library_open: bool,
    pub library_part: Part,
    pub library_edit: Option<u64>,
    pub library_draft: Option<(String, CharacterLook)>,
    pub characters: CharacterLibrary,
    characters_saved: CharacterLibrary,
}

impl<S: SceneDoc> Workspace<S> {
    pub fn open(project: Project) -> Result<Self, ProjectError> {
        let characters = project.load_characters()?;
        let mut workspace = Self {
            scenes: project.scenes()?,
            assets: project.assets()?,
            project,
            current: None,
            scene: S::default(),
            saved: S::default(),
            history: History::new(S::default()),
            selected: None,
            tool: S::Tool::default(),
            snap: true,
            status: None,
            dialog: None,
            library_open: false,
            library_part: Part::Hair,
            library_edit: None,
            library_draft: None,
            characters_saved: characters.clone(),
            characters,
        };
        let start = workspace
            .project
            .manifest
            .start_scene
            .clone()
            .filter(|s| workspace.scenes.contains(s))
            .or_else(|| workspace.scenes.first().cloned());
        if let Some(name) = start {
            workspace.load(&name)?;
        }
        Ok(workspace)
    }

    pub fn dirty(&self) -> bool {
        self.current.is_some() && self.scene != self.saved
    }

    pub fn info(&mut self, text: impl Into<String>) {
        self.status = Some(Status {
            text: text.into(),
            error: false,
        });
    }

    pub fn error(&mut self, text: impl std::fmt::Display) {
        self.status = Some(Status {
            text: text.to_string(),
            error: true,
        });
    }

    fn load(&mut self, name: &str) -> Result<(), ProjectError> {
        let scene: S = self.project.load_scene(name)?;
        self.current = Some(name.to_string());
        self.saved = scene.clone();
        self.history = History::new(scene.clone());
        self.scene = scene;
        self.selected = None;
        Ok(())
    }

    pub fn save(&mut self) {
        let Some(name) = self.current.clone() else {
            return;
        };
        match self.project.save_scene(&name, &self.scene) {
            Ok(()) => {
                self.saved = self.scene.clone();
                self.info(tf("saved_scene", &[("name", &name)]));
            }
            Err(e) => self.error(tf("cannot_save_scene", &[("name", &name), ("error", &e)])),
        }
    }

    pub fn save_if_dirty(&mut self) {
        if self.dirty() {
            self.save();
        }
        self.flush_characters();
    }

    pub fn flush_characters(&mut self) {
        if self.characters == self.characters_saved {
            return;
        }
        if let Err(e) = self.project.save_characters(&self.characters) {
            self.error(tf("cannot_save_library", &[("error", &e)]));
        }
        self.characters_saved = self.characters.clone();
    }

    pub fn save_character(&mut self, name: &str, look: CharacterLook) -> u64 {
        let id = self.characters.add(name, look);
        self.library_draft = None;
        self.library_edit = Some(id);
        let name = self
            .characters
            .get(id)
            .map_or_else(String::new, |c| c.name.clone());
        self.info(tf("saved_character", &[("name", &name)]));
        id
    }

    pub fn delete_character(&mut self, id: u64) {
        if let Some(character) = self.characters.remove(id) {
            self.info(tf("deleted_character", &[("name", &character.name)]));
        }
        if self.library_edit == Some(id) {
            self.library_edit = None;
        }
    }

    pub fn start_draft(&mut self) {
        let look = CharacterLook::random(self.random_seed());
        self.library_draft = Some((self.characters.unique_name(&t("character")), look));
        self.library_open = true;
    }

    pub fn save_draft(&mut self) {
        if let Some((name, look)) = self.library_draft.take() {
            self.save_character(&name, look);
        }
    }

    pub fn edit_character(&mut self, id: u64) {
        self.library_draft = None;
        self.library_edit = Some(id);
        self.library_open = true;
    }

    pub fn look_target(&self) -> Option<LookTarget> {
        if self.library_draft.is_some() {
            return Some(LookTarget::Draft);
        }
        if let Some(id) = self
            .library_edit
            .filter(|id| self.characters.get(*id).is_some())
        {
            return Some(LookTarget::Saved(id));
        }
        self.selected
            .filter(|id| self.scene.character(*id).is_some())
            .map(LookTarget::Entity)
    }

    pub fn target_look(&self) -> Option<CharacterLook> {
        match self.look_target()? {
            LookTarget::Draft => self.library_draft.as_ref().map(|(_, look)| *look),
            LookTarget::Saved(id) => self.characters.get(id).map(|c| c.look),
            LookTarget::Entity(id) => self.scene.character(id),
        }
    }

    pub fn set_target_look(&mut self, look: CharacterLook) {
        match self.look_target() {
            Some(LookTarget::Draft) => {
                if let Some((_, current)) = &mut self.library_draft {
                    *current = look;
                }
            }
            Some(LookTarget::Saved(id)) => {
                if let Some(character) = self.characters.get_mut(id) {
                    character.look = look;
                }
            }
            Some(LookTarget::Entity(id)) => self.scene.set_character(id, Some(look)),
            None => {}
        }
    }

    pub fn open_scene(&mut self, name: &str) {
        if self.current.as_deref() == Some(name) {
            return;
        }
        self.save_if_dirty();
        if let Err(e) = self.load(name) {
            self.error(tf("cannot_open_scene", &[("name", &name), ("error", &e)]));
        }
    }

    pub fn refresh(&mut self) {
        match (self.project.scenes(), self.project.assets()) {
            (Ok(scenes), Ok(assets)) => {
                self.scenes = scenes;
                self.assets = assets;
            }
            (Err(e), _) | (_, Err(e)) => self.error(e),
        }
    }

    pub fn create_scene(&mut self, name: &str) -> Result<(), ProjectError> {
        let name = self.project.create_scene(name)?;
        self.refresh();
        self.open_scene(&name);
        Ok(())
    }

    pub fn rename_scene(&mut self, from: &str, to: &str) -> Result<(), ProjectError> {
        if self.current.as_deref() == Some(from) {
            self.save_if_dirty();
        }
        let to = self.project.rename_scene(from, to)?;
        if self.current.as_deref() == Some(from) {
            self.current = Some(to);
        }
        self.refresh();
        Ok(())
    }

    pub fn delete_scene(&mut self, name: &str) {
        if let Err(e) = self.project.delete_scene(name) {
            self.error(e);
            return;
        }
        self.refresh();
        if self.current.as_deref() == Some(name) {
            self.current = None;
            self.scene = S::default();
            self.saved = self.scene.clone();
            self.history = History::new(self.scene.clone());
            self.selected = None;
            if let Some(next) = self.scenes.first().cloned() {
                self.open_scene(&next);
            }
        }
        self.info(tf("deleted_scene", &[("name", &name)]));
    }

    pub fn set_start_scene(&mut self, name: &str) {
        self.project.manifest.start_scene = Some(name.to_string());
        if let Err(e) = self.project.save_manifest() {
            self.error(e);
        }
    }

    pub fn import_assets(&mut self, paths: &[impl AsRef<Path>], cache: &mut ImageCache) {
        let mut imported = Vec::new();
        for path in paths {
            match self.project.import_asset(path.as_ref()) {
                Ok(name) => {
                    cache.forget(&name);
                    imported.push(name);
                }
                Err(e) => {
                    self.error(format!("{}: {e}", path.as_ref().display()));
                    self.refresh();
                    return;
                }
            }
        }
        self.refresh();
        if !imported.is_empty() {
            self.info(tf("imported_assets", &[("names", &imported.join(", "))]));
        }
    }

    pub fn delete_asset(&mut self, name: &str, cache: &mut ImageCache) {
        self.scene.clear_sprite(name);
        match self.project.delete_asset(name) {
            Ok(()) => {
                cache.forget(name);
                self.info(tf("deleted_asset", &[("name", &name)]));
            }
            Err(e) => self.error(e),
        }
        self.refresh();
    }

    pub fn undo(&mut self) {
        self.history.undo(&mut self.scene);
        self.fix_selection();
    }

    pub fn redo(&mut self) {
        self.history.redo(&mut self.scene);
        self.fix_selection();
    }

    pub fn can_undo(&self) -> bool {
        self.history.can_undo(&self.scene)
    }

    pub fn can_redo(&self) -> bool {
        self.history.can_redo()
    }

    fn fix_selection(&mut self) {
        if self.selected.is_some_and(|id| !self.scene.contains(id)) {
            self.selected = None;
        }
    }

    pub fn selected_look(&self) -> Option<CharacterLook> {
        self.selected.and_then(|id| self.scene.character(id))
    }

    pub fn random_seed(&self) -> u64 {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos() as u64);
        nanos ^ self.scene.next_id().wrapping_mul(0x9E37_79B9)
    }
}

pub fn track_history<S: SceneDoc>(
    mut workspace: ResMut<Workspace<S>>,
    mouse: Res<ButtonInput<MouseButton>>,
    area: Res<UiArea>,
) {
    let settling = mouse.pressed(MouseButton::Left) || area.pointer_busy || area.keyboard_busy;
    if !settling {
        let workspace = &mut *workspace;
        workspace.history.commit(&workspace.scene);
        workspace.flush_characters();
    }
}
