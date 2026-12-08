use std::path::Path;

use bevy::prelude::*;
use serde::Serialize;
use serde::de::DeserializeOwned;
use strator_library::character::{CharacterLook, Part};
use strator_library::model::Bone;
use strator_library::motion::{Key, Motion, MotionRef, MotionSet};
use strator_project::{
    CharacterLibrary, MotionLibrary, Project, ProjectError, Screen, SharedLibrary, Startup,
    copy_character,
};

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

    fn motions(&self, _id: u64) -> Option<MotionSet> {
        None
    }

    fn set_motions(&mut self, _id: u64, _motions: MotionSet) {}

    fn forget_motion(&mut self, _motion: &MotionRef) {}

    fn rename_scene_refs(&mut self, _from: &str, _to: &str) -> bool {
        false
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
pub struct MotionEdit {
    pub id: u64,
    pub key: Option<usize>,
    pub bone: Bone,
    pub time: f32,
    pub playing: bool,
    pub yaw: f32,
}

impl MotionEdit {
    pub fn new(id: u64) -> Self {
        Self {
            id,
            key: Some(0),
            bone: Bone::UpperArmRight,
            time: 0.0,
            playing: true,
            yaw: 0.6,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SharedTab {
    #[default]
    Characters,
    Movements,
    Assets,
}

#[derive(Debug, Clone, Default)]
pub struct SharedView {
    pub characters: CharacterLibrary,
    pub motions: MotionLibrary,
    pub assets: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScreenRef {
    Strator,
    Splash(usize),
    Menu,
    Win,
    Lose,
    Settings,
}

impl ScreenRef {
    pub fn has_buttons(self) -> bool {
        matches!(self, ScreenRef::Menu | ScreenRef::Win | ScreenRef::Lose)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ItemDrag {
    Move { id: u64, grab: [f32; 2] },
    Resize { id: u64 },
}

#[derive(Debug, Clone)]
pub struct StartupEdit {
    pub screen: ScreenRef,
    pub item: Option<u64>,
    pub drag: Option<ItemDrag>,
    pub language: Option<String>,
    pub preview: Option<f32>,
    pub playing: bool,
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
    pub motions: MotionLibrary,
    motions_saved: MotionLibrary,
    pub motion_edit: Option<MotionEdit>,
    pub preview_motion: Option<(LookTarget, MotionRef)>,
    pub key_clipboard: Option<Key>,
    pub shared: Option<SharedLibrary>,
    pub shared_open: bool,
    pub shared_tab: SharedTab,
    pub shared_view: Option<SharedView>,
    pub startup: Startup,
    startup_saved: Startup,
    startup_history: History<Startup>,
    pub startup_edit: Option<StartupEdit>,
}

impl<S: SceneDoc> Workspace<S> {
    pub fn open(project: Project) -> Result<Self, ProjectError> {
        let characters = project.load_characters()?;
        let motions = project.load_motions()?;
        let startup = project.load_startup()?;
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
            motions_saved: motions.clone(),
            motions,
            motion_edit: None,
            preview_motion: None,
            key_clipboard: None,
            shared: crate::recent::config_dir().map(|dir| SharedLibrary::new(dir.join("library"))),
            shared_open: false,
            shared_tab: SharedTab::default(),
            shared_view: None,
            startup_saved: startup.clone(),
            startup_history: History::new(startup.clone()),
            startup,
            startup_edit: None,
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
        self.flush_libraries();
    }

    pub fn flush_libraries(&mut self) {
        if self.startup != self.startup_saved {
            if let Err(e) = self.project.save_startup(&self.startup) {
                self.error(tf("cannot_save_startup", &[("error", &e)]));
            }
            self.startup_saved = self.startup.clone();
        }
        if self.characters != self.characters_saved {
            if let Err(e) = self.project.save_characters(&self.characters) {
                self.error(tf("cannot_save_library", &[("error", &e)]));
            }
            self.characters_saved = self.characters.clone();
        }
        if self.motions != self.motions_saved {
            if let Err(e) = self.project.save_motions(&self.motions) {
                self.error(tf("cannot_save_library", &[("error", &e)]));
            }
            self.motions_saved = self.motions.clone();
        }
    }

    pub fn save_character(&mut self, name: &str, look: CharacterLook) -> u64 {
        self.save_character_with(name, look, MotionSet::default())
    }

    pub fn save_character_with(
        &mut self,
        name: &str,
        look: CharacterLook,
        motions: MotionSet,
    ) -> u64 {
        let id = self.characters.add_with_motions(name, look, motions);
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

    pub fn previewed_motion(&self) -> Option<&MotionRef> {
        let (target, motion) = self.preview_motion.as_ref()?;
        (self.library_open && self.look_target() == Some(*target)).then_some(motion)
    }

    pub fn target_motions(&self) -> Option<MotionSet> {
        match self.look_target()? {
            LookTarget::Draft => None,
            LookTarget::Saved(id) => self.characters.get(id).map(|c| c.motions.clone()),
            LookTarget::Entity(id) => self.scene.motions(id),
        }
    }

    pub fn set_target_motions(&mut self, motions: MotionSet) {
        match self.look_target() {
            Some(LookTarget::Saved(id)) => {
                if let Some(character) = self.characters.get_mut(id) {
                    character.motions = motions;
                }
            }
            Some(LookTarget::Entity(id)) => self.scene.set_motions(id, motions),
            _ => {}
        }
    }

    pub fn motion(&self, motion: &MotionRef) -> &Motion {
        crate::model::resolve(motion, &self.motions)
    }

    pub fn create_motion(&mut self, mut motion: Motion) -> u64 {
        if motion.name.is_empty() {
            motion.name = t("movement");
        }
        let id = self.motions.add(motion);
        self.motion_edit = Some(MotionEdit::new(id));
        id
    }

    pub fn delete_motion(&mut self, id: u64) {
        let Some(motion) = self.motions.remove(id) else {
            return;
        };
        let gone = MotionRef::Project(id);
        for character in &mut self.characters.characters {
            self.motions.forget(&mut character.motions, id);
        }
        self.scene.forget_motion(&gone);
        if self.motion_edit.as_ref().is_some_and(|e| e.id == id) {
            self.motion_edit = None;
        }
        if self
            .preview_motion
            .as_ref()
            .is_some_and(|(_, m)| *m == gone)
        {
            self.preview_motion = None;
        }
        self.info(tf("deleted_movement", &[("name", &motion.name)]));
    }

    fn with_shared(
        &mut self,
        run: impl FnOnce(&mut Self, &SharedLibrary) -> Result<String, ProjectError>,
    ) {
        let Some(shared) = self.shared.clone() else {
            self.error(t("no_shared_library"));
            return;
        };
        self.shared_view = None;
        match run(self, &shared) {
            Ok(text) => self.info(text),
            Err(e) => self.error(tf("cannot_use_shared_library", &[("error", &e)])),
        }
    }

    pub fn export_character(&mut self, id: u64) {
        self.with_shared(|ws, shared| {
            let mut characters = shared.load_characters()?;
            let mut motions = shared.load_motions()?;
            copy_character(
                (&ws.characters, &ws.motions),
                id,
                (&mut characters, &mut motions),
            );
            shared.save_motions(&motions)?;
            shared.save_characters(&characters)?;
            let name = ws
                .characters
                .get(id)
                .map_or_else(String::new, |c| c.name.clone());
            Ok(tf("exported", &[("name", &name)]))
        });
    }

    pub fn import_character(&mut self, id: u64) {
        self.with_shared(|ws, shared| {
            let characters = shared.load_characters()?;
            let motions = shared.load_motions()?;
            let copied = copy_character(
                (&characters, &motions),
                id,
                (&mut ws.characters, &mut ws.motions),
            );
            if let Some(copied) = copied {
                ws.edit_character(copied);
            }
            let name = characters
                .get(id)
                .map_or_else(String::new, |c| c.name.clone());
            Ok(tf("imported", &[("name", &name)]))
        });
    }

    pub fn export_motion(&mut self, id: u64) {
        self.with_shared(|ws, shared| {
            let mut motions = shared.load_motions()?;
            ws.motions.copy_into(id, &mut motions);
            shared.save_motions(&motions)?;
            let name = ws
                .motions
                .get(id)
                .map_or_else(String::new, |m| m.name.clone());
            Ok(tf("exported", &[("name", &name)]))
        });
    }

    pub fn import_motion(&mut self, id: u64) {
        self.with_shared(|ws, shared| {
            let motions = shared.load_motions()?;
            if let Some(copied) = motions.copy_into(id, &mut ws.motions) {
                ws.motion_edit = Some(MotionEdit::new(copied));
            }
            let name = motions.get(id).map_or_else(String::new, |m| m.name.clone());
            Ok(tf("imported", &[("name", &name)]))
        });
    }

    pub fn export_asset(&mut self, name: &str) {
        let path = self.project.asset_path(name);
        self.with_shared(|_, shared| {
            shared.add_asset(&path)?;
            Ok(tf("exported", &[("name", &name)]))
        });
    }

    pub fn shared_view(&mut self) -> Option<&SharedView> {
        if self.shared_view.is_none() {
            let shared = self.shared.clone()?;
            let loaded = (|| -> Result<SharedView, ProjectError> {
                Ok(SharedView {
                    characters: shared.load_characters()?,
                    motions: shared.load_motions()?,
                    assets: shared.assets()?,
                })
            })();
            match loaded {
                Ok(view) => self.shared_view = Some(view),
                Err(e) => {
                    self.error(tf("cannot_use_shared_library", &[("error", &e)]));
                    self.shared_view = Some(SharedView::default());
                }
            }
        }
        self.shared_view.as_ref()
    }

    pub fn remove_shared_character(&mut self, id: u64) {
        self.with_shared(|_, shared| {
            let mut characters = shared.load_characters()?;
            let name = characters.remove(id).map_or_else(String::new, |c| c.name);
            shared.save_characters(&characters)?;
            Ok(tf("removed_from_shared", &[("name", &name)]))
        });
    }

    pub fn remove_shared_motion(&mut self, id: u64) {
        self.with_shared(|_, shared| {
            let mut motions = shared.load_motions()?;
            let name = motions.remove(id).map_or_else(String::new, |m| m.name);
            let mut characters = shared.load_characters()?;
            for character in &mut characters.characters {
                motions.forget(&mut character.motions, id);
            }
            shared.save_characters(&characters)?;
            shared.save_motions(&motions)?;
            Ok(tf("removed_from_shared", &[("name", &name)]))
        });
    }

    pub fn remove_shared_asset(&mut self, name: &str) {
        self.with_shared(|_, shared| {
            shared.remove_asset(name)?;
            Ok(tf("removed_from_shared", &[("name", &name)]))
        });
    }

    pub fn import_asset_from_shared(&mut self, name: &str, cache: &mut ImageCache) {
        let Some(shared) = self.shared.clone() else {
            return;
        };
        self.import_assets(&[shared.asset_path(name)], cache);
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
        self.startup.rename_scene(from, &to);
        if self.current.as_deref() == Some(from) {
            self.current = Some(to.clone());
        }
        self.refresh();
        for name in self.scenes.clone() {
            if self.current.as_deref() == Some(name.as_str()) {
                self.scene.rename_scene_refs(from, &to);
                continue;
            }
            let Ok(mut scene) = self.project.load_scene::<S>(&name) else {
                continue;
            };
            if scene.rename_scene_refs(from, &to)
                && let Err(e) = self.project.save_scene(&name, &scene)
            {
                self.error(e);
            }
        }
        Ok(())
    }

    pub fn delete_scene(&mut self, name: &str) {
        if let Err(e) = self.project.delete_scene(name) {
            self.error(e);
            return;
        }
        self.startup.forget_scene(name);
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
        self.startup.forget_asset(name);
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
        if self.startup_edit.is_some() {
            self.startup_history.undo(&mut self.startup);
            self.fix_startup_edit();
            return;
        }
        self.history.undo(&mut self.scene);
        self.fix_selection();
    }

    pub fn redo(&mut self) {
        if self.startup_edit.is_some() {
            self.startup_history.redo(&mut self.startup);
            self.fix_startup_edit();
            return;
        }
        self.history.redo(&mut self.scene);
        self.fix_selection();
    }

    pub fn can_undo(&self) -> bool {
        if self.startup_edit.is_some() {
            return self.startup_history.can_undo(&self.startup);
        }
        self.history.can_undo(&self.scene)
    }

    pub fn can_redo(&self) -> bool {
        if self.startup_edit.is_some() {
            return self.startup_history.can_redo();
        }
        self.history.can_redo()
    }

    pub fn screen(&self, screen: ScreenRef) -> Option<&Screen> {
        match screen {
            ScreenRef::Strator | ScreenRef::Settings => None,
            ScreenRef::Splash(index) => self.startup.splashes.get(index),
            ScreenRef::Menu => self.startup.menu.as_ref(),
            ScreenRef::Win => self.startup.win.as_ref(),
            ScreenRef::Lose => self.startup.lose.as_ref(),
        }
    }

    pub fn screen_mut(&mut self, screen: ScreenRef) -> Option<&mut Screen> {
        match screen {
            ScreenRef::Strator | ScreenRef::Settings => None,
            ScreenRef::Splash(index) => self.startup.splashes.get_mut(index),
            ScreenRef::Menu => self.startup.menu.as_mut(),
            ScreenRef::Win => self.startup.win.as_mut(),
            ScreenRef::Lose => self.startup.lose.as_mut(),
        }
    }

    pub fn fix_startup_edit(&mut self) {
        let Some(edit) = self.startup_edit.clone() else {
            return;
        };
        let screen = match edit.screen {
            ScreenRef::Splash(i) if i >= self.startup.splashes.len() => self
                .startup
                .splashes
                .len()
                .checked_sub(1)
                .map_or(ScreenRef::Strator, ScreenRef::Splash),
            ScreenRef::Menu if self.startup.menu.is_none() => ScreenRef::Strator,
            ScreenRef::Win if self.startup.win.is_none() => ScreenRef::Strator,
            ScreenRef::Lose if self.startup.lose.is_none() => ScreenRef::Strator,
            other => other,
        };
        let item = edit
            .item
            .filter(|id| self.screen(screen).is_some_and(|s| s.get(*id).is_some()));
        self.startup_edit = Some(StartupEdit {
            screen,
            item,
            drag: edit.drag.filter(|_| item.is_some()),
            preview: edit.preview.filter(|_| screen == edit.screen),
            playing: edit.playing && screen == edit.screen,
            language: edit.language.filter(|code| {
                self.startup
                    .settings
                    .languages
                    .iter()
                    .skip(1)
                    .any(|l| l.code == *code)
            }),
        });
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
        workspace.startup_history.commit(&workspace.startup);
        workspace.flush_libraries();
    }
}
