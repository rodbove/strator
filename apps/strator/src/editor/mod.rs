mod canvas;
mod history;
mod library;
mod ui;

use std::path::Path;

use bevy::prelude::*;
use strator_library::character::Part;
use strator_project::{Entity2d, EntityKind, Project, ProjectError, ProjectKind, Scene2d};

use crate::AppState;
use crate::images::ImageCache;
use history::History;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    Select,
    Block,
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

#[derive(Debug, Clone)]
pub struct Status {
    pub text: String,
    pub error: bool,
}

#[derive(Resource)]
pub struct Workspace {
    pub project: Project,
    pub scenes: Vec<String>,
    pub assets: Vec<String>,
    pub current: Option<String>,
    pub scene: Scene2d,
    saved: Scene2d,
    history: History,
    pub selected: Option<u64>,
    pub tool: Tool,
    pub snap: bool,
    pub status: Option<Status>,
    pub dialog: Option<Dialog>,
    pub library_open: bool,
    pub library_part: Part,
}

pub fn plugin(app: &mut App) {
    app.add_plugins((ui::plugin, canvas::plugin)).add_systems(
        Last,
        track_history
            .run_if(in_state(AppState::Editor))
            .run_if(resource_exists::<Workspace>),
    );
}

impl Workspace {
    pub fn open(project: Project) -> Result<Self, ProjectError> {
        let mut workspace = Self {
            scenes: project.scenes()?,
            assets: project.assets()?,
            project,
            current: None,
            scene: Scene2d::default(),
            saved: Scene2d::default(),
            history: History::new(Scene2d::default()),
            selected: None,
            tool: Tool::Select,
            snap: true,
            status: None,
            dialog: None,
            library_open: false,
            library_part: Part::Hair,
        };
        if workspace.project.kind() == ProjectKind::TwoD {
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
        let scene = self.project.load_scene(name)?;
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
                self.info(format!("Saved scene '{name}'"));
            }
            Err(e) => self.error(format!("Cannot save '{name}': {e}")),
        }
    }

    pub fn save_if_dirty(&mut self) {
        if self.dirty() {
            self.save();
        }
    }

    pub fn open_scene(&mut self, name: &str) {
        if self.current.as_deref() == Some(name) {
            return;
        }
        self.save_if_dirty();
        if let Err(e) = self.load(name) {
            self.error(format!("Cannot open '{name}': {e}"));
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
            self.scene = Scene2d::default();
            self.saved = self.scene.clone();
            self.history = History::new(self.scene.clone());
            self.selected = None;
            if let Some(next) = self.scenes.first().cloned() {
                self.open_scene(&next);
            }
        }
        self.info(format!("Deleted scene '{name}'"));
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
            self.info(format!("Imported {}", imported.join(", ")));
        }
    }

    pub fn delete_asset(&mut self, name: &str, cache: &mut ImageCache) {
        if self.scene.uses_sprite(name) {
            for entity in &mut self.scene.entities {
                if entity.sprite.as_deref() == Some(name) {
                    entity.sprite = None;
                }
            }
        }
        match self.project.delete_asset(name) {
            Ok(()) => {
                cache.forget(name);
                self.info(format!("Deleted asset '{name}'"));
            }
            Err(e) => self.error(e),
        }
        self.refresh();
    }

    pub fn add_entity(&mut self, entity: Entity2d) {
        if self.current.is_none() {
            self.error("Create or open a scene first");
            return;
        }
        if matches!(entity.kind, EntityKind::Player(_)) && self.scene.player().is_some() {
            self.error("The scene already has a player");
            return;
        }
        self.selected = Some(self.scene.add(entity));
    }

    pub fn delete_selected(&mut self) {
        if let Some(id) = self.selected.take() {
            self.scene.remove(id);
        }
    }

    pub fn duplicate_selected(&mut self) {
        let Some(entity) = self.selected.and_then(|id| self.scene.get(id)).cloned() else {
            return;
        };
        if matches!(entity.kind, EntityKind::Player(_)) {
            self.error("A scene can have only one player");
            return;
        }
        let mut copy = entity;
        copy.position += Vec2::splat(self.scene.grid.max(8.0));
        self.selected = Some(self.scene.add(copy));
    }

    pub fn reorder_selected(&mut self, to_front: bool) {
        let Some(id) = self.selected else { return };
        if let Some(entity) = self.scene.remove(id) {
            if to_front {
                self.scene.entities.push(entity);
            } else {
                self.scene.entities.insert(0, entity);
            }
        }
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
        if self.selected.is_some_and(|id| self.scene.get(id).is_none()) {
            self.selected = None;
        }
    }

    pub fn snap_value(&self, v: Vec2) -> Vec2 {
        let grid = self.scene.grid;
        if self.snap && grid > 0.0 {
            (v / grid).round() * grid
        } else {
            v
        }
    }
}

fn track_history(
    mut workspace: ResMut<Workspace>,
    mouse: Res<ButtonInput<MouseButton>>,
    area: Res<crate::view::UiArea>,
) {
    let settling = mouse.pressed(MouseButton::Left) || area.pointer_busy || area.keyboard_busy;
    if !settling {
        let workspace = &mut *workspace;
        workspace.history.commit(&workspace.scene);
    }
}
