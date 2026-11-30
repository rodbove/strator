mod canvas;
pub mod effects;
pub mod global;
pub mod library;
pub mod settings;
pub mod startup;
pub mod ui;

use bevy::prelude::*;
use strator_library::character::CharacterLook;
use strator_project::{Entity2d, EntityKind, Scene2d};

use crate::AppState;
use crate::i18n::t;
use crate::workspace::{SceneDoc, track_history};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tool {
    #[default]
    Select,
    Block,
}

pub type Workspace = crate::workspace::Workspace<Scene2d>;

impl SceneDoc for Scene2d {
    type Tool = Tool;

    fn contains(&self, id: u64) -> bool {
        self.get(id).is_some()
    }

    fn next_id(&self) -> u64 {
        Scene2d::next_id(self)
    }

    fn character(&self, id: u64) -> Option<CharacterLook> {
        self.get(id).and_then(|e| e.character)
    }

    fn set_character(&mut self, id: u64, look: Option<CharacterLook>) {
        if let Some(entity) = self.get_mut(id) {
            entity.character = look;
        }
    }

    fn has_character_slot(&self, id: u64) -> bool {
        self.get(id).is_some()
    }

    fn make_character(&mut self, id: u64) {
        if let Some(entity) = self.get_mut(id) {
            entity.character = Some(CharacterLook::default());
            entity.color = [1.0, 1.0, 1.0];
        }
    }

    fn uses_sprite(&self, asset: &str) -> bool {
        Scene2d::uses_sprite(self, asset)
    }

    fn clear_sprite(&mut self, asset: &str) {
        for entity in &mut self.entities {
            if entity.sprite.as_deref() == Some(asset) {
                entity.sprite = None;
            }
        }
    }
}

pub fn plugin(app: &mut App) {
    app.add_plugins((ui::plugin, canvas::plugin)).add_systems(
        Last,
        track_history::<Scene2d>
            .run_if(in_state(AppState::Editor))
            .run_if(resource_exists::<Workspace>),
    );
}

impl Workspace {
    pub fn add_entity(&mut self, entity: Entity2d) {
        if self.current.is_none() {
            self.error(t("create_or_open_a_scene_first"));
            return;
        }
        if matches!(entity.kind, EntityKind::Player(_)) && self.scene.player().is_some() {
            self.error(t("the_scene_already_has_a_player"));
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
            self.error(t("a_scene_can_have_only_one_player"));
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

    pub fn snap_value(&self, v: Vec2) -> Vec2 {
        let grid = self.scene.grid;
        if self.snap && grid > 0.0 {
            (v / grid).round() * grid
        } else {
            v
        }
    }
}
