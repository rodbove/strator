mod canvas;
mod game_ui;
mod motion_ui;
mod ui;

use bevy::prelude::*;
use strator_library::character::CharacterLook;
use strator_library::motion::{MotionRef, MotionSet};
use strator_project::{Entity3d, EntityKind, Scene3d, TileMaterial};

use crate::AppState;
use crate::i18n::t;
use crate::view::IsoMode;
use crate::workspace::{SceneDoc, track_history};

pub use canvas::{pick_point, spawn_scene};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tool3d {
    #[default]
    Select,
    Paint,
    Raise,
    Lower,
    Erase,
    Box,
}

impl Tool3d {
    pub const ALL: [Tool3d; 6] = [
        Tool3d::Select,
        Tool3d::Paint,
        Tool3d::Raise,
        Tool3d::Lower,
        Tool3d::Erase,
        Tool3d::Box,
    ];

    pub fn label(self) -> String {
        match self {
            Tool3d::Select => t("select"),
            Tool3d::Paint => t("paint_tiles"),
            Tool3d::Raise => t("raise"),
            Tool3d::Lower => t("lower"),
            Tool3d::Erase => t("erase"),
            Tool3d::Box => t("box"),
        }
    }

    pub fn hint(self) -> String {
        match self {
            Tool3d::Select => t("1_or_v_select_and_drag_entities"),
            Tool3d::Paint => t("2_or_b_drag_to_paint_tiles_with_the"),
            Tool3d::Raise => t("3_click_a_tile_to_raise_it"),
            Tool3d::Lower => t("4_click_a_tile_to_lower_it"),
            Tool3d::Erase => t("5_or_x_drag_to_remove_tiles"),
            Tool3d::Box => t("6_click_a_surface_to_place_a_box"),
        }
    }
}

#[derive(Resource, Debug, Clone, Copy)]
pub struct Brush {
    pub material: TileMaterial,
    pub height: i32,
}

impl Default for Brush {
    fn default() -> Self {
        Self {
            material: TileMaterial::Grass,
            height: 0,
        }
    }
}

pub type Workspace3d = crate::workspace::Workspace<Scene3d>;

impl SceneDoc for Scene3d {
    type Tool = Tool3d;

    fn contains(&self, id: u64) -> bool {
        self.get(id).is_some()
    }

    fn next_id(&self) -> u64 {
        Scene3d::next_id(self)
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
        self.get(id).is_some_and(|e| {
            matches!(e.role, None | Some(strator_project::Role::Rival(_)))
                && (e.character.is_some() || e.kind != EntityKind::Block)
        })
    }

    fn make_character(&mut self, id: u64) {
        if let Some(entity) = self.get_mut(id) {
            entity.character = Some(CharacterLook::default());
            entity.size = strator_project::MODEL_SIZE;
        }
    }

    fn motions(&self, id: u64) -> Option<MotionSet> {
        self.get(id)
            .filter(|e| e.character.is_some())
            .map(|e| e.motions.clone())
    }

    fn set_motions(&mut self, id: u64, motions: MotionSet) {
        if let Some(entity) = self.get_mut(id) {
            entity.motions = motions;
        }
    }

    fn rename_scene_refs(&mut self, from: &str, to: &str) -> bool {
        self.rename_scene(from, to)
    }

    fn forget_motion(&mut self, motion: &MotionRef) {
        for entity in &mut self.entities {
            entity.motions.slots.retain(|_, m| m != motion);
            entity.motions.custom.retain(|_, m| m != motion);
        }
    }
}

impl Workspace3d {
    pub fn add_entity(&mut self, entity: Entity3d) {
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
        copy.position.x += 1.0;
        self.selected = Some(self.scene.add(copy));
    }

    pub fn ground_at(&self, x: f32, z: f32) -> f32 {
        self.scene
            .tile(x.floor() as i32, z.floor() as i32)
            .map_or(0.0, |t| t.top())
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Brush>()
        .add_plugins((canvas::plugin, ui::plugin))
        .add_systems(Update, sync_iso_mode)
        .add_systems(
            Last,
            track_history::<Scene3d>
                .run_if(in_state(AppState::Editor))
                .run_if(resource_exists::<Workspace3d>),
        );
}

fn sync_iso_mode(workspace: Option<Res<Workspace3d>>, mut iso: ResMut<IsoMode>) {
    let wanted = IsoMode(workspace.is_some());
    if *iso != wanted {
        *iso = wanted;
    }
}
