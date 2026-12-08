use glam::Vec3;
use serde::{Deserialize, Serialize};
use strator_library::character::CharacterLook;
use strator_library::motion::MotionSet;

use crate::{
    Door, EntityKind, GameRules, PICKUP_SIZE, Pickup, PlayerSettings, Rival, Role, Trigger,
};

pub const TILE_STEP: f32 = 0.5;
pub const TILE_BASE: f32 = -0.5;
pub const MAX_TILE_HEIGHT: i32 = 24;
pub const MODEL_SIZE: Vec3 = Vec3::new(0.5, 1.8, 0.5);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TileMaterial {
    Grass,
    Dirt,
    Stone,
    Sand,
    Water,
    Wood,
}

impl TileMaterial {
    pub const ALL: [TileMaterial; 6] = [
        TileMaterial::Grass,
        TileMaterial::Dirt,
        TileMaterial::Stone,
        TileMaterial::Sand,
        TileMaterial::Water,
        TileMaterial::Wood,
    ];

    pub fn label(self) -> &'static str {
        match self {
            TileMaterial::Grass => "Grass",
            TileMaterial::Dirt => "Dirt",
            TileMaterial::Stone => "Stone",
            TileMaterial::Sand => "Sand",
            TileMaterial::Water => "Water",
            TileMaterial::Wood => "Wood",
        }
    }

    pub fn color(self) -> [f32; 3] {
        match self {
            TileMaterial::Grass => [0.36, 0.62, 0.3],
            TileMaterial::Dirt => [0.48, 0.34, 0.22],
            TileMaterial::Stone => [0.55, 0.56, 0.6],
            TileMaterial::Sand => [0.86, 0.78, 0.55],
            TileMaterial::Water => [0.25, 0.48, 0.8],
            TileMaterial::Wood => [0.6, 0.42, 0.25],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tile {
    pub x: i32,
    pub z: i32,
    pub height: i32,
    pub material: TileMaterial,
}

impl Tile {
    pub fn top(&self) -> f32 {
        self.height as f32 * TILE_STEP
    }

    pub fn min(&self) -> Vec3 {
        Vec3::new(
            self.x as f32,
            TILE_BASE.min(self.top() - 0.5),
            self.z as f32,
        )
    }

    pub fn max(&self) -> Vec3 {
        Vec3::new(self.x as f32 + 1.0, self.top(), self.z as f32 + 1.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Movement {
    Keyboard,
    Click,
    #[default]
    Both,
}

impl Movement {
    pub const ALL: [Movement; 3] = [Movement::Keyboard, Movement::Click, Movement::Both];

    pub fn label(self) -> &'static str {
        match self {
            Movement::Keyboard => "Keyboard (WASD)",
            Movement::Click => "Click to move",
            Movement::Both => "Keyboard and click",
        }
    }

    pub fn keyboard(self) -> bool {
        self != Movement::Click
    }

    pub fn click(self) -> bool {
        self != Movement::Keyboard
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Scene3d {
    pub gravity: f32,
    pub background: [f32; 3],
    #[serde(default)]
    pub movement: Movement,
    pub tiles: Vec<Tile>,
    pub entities: Vec<Entity3d>,
    #[serde(default, skip_serializing_if = "GameRules::is_default")]
    pub rules: GameRules,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Entity3d {
    pub id: u64,
    pub name: String,
    pub position: Vec3,
    pub size: Vec3,
    pub color: [f32; 3],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub character: Option<CharacterLook>,
    #[serde(default, skip_serializing_if = "MotionSet::is_default")]
    pub motions: MotionSet,
    pub kind: EntityKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<Role>,
}

impl Default for Scene3d {
    fn default() -> Self {
        Self {
            gravity: 25.0,
            background: [0.55, 0.72, 0.86],
            movement: Movement::Both,
            tiles: Vec::new(),
            entities: Vec::new(),
            rules: GameRules::default(),
        }
    }
}

impl Scene3d {
    pub fn starter() -> Self {
        let mut scene = Self::default();
        for x in -7..7 {
            for z in -7..7 {
                scene.set_tile(x, z, 0, TileMaterial::Grass);
            }
        }
        for x in 2..5 {
            for z in -5..-2 {
                scene.set_tile(x, z, 2, TileMaterial::Stone);
            }
        }
        for z in -5..-2 {
            scene.set_tile(1, z, 1, TileMaterial::Stone);
        }
        for x in -7..7 {
            scene.set_tile(x, 4, 0, TileMaterial::Sand);
            scene.set_tile(x, 5, -1, TileMaterial::Water);
            scene.set_tile(x, 6, -1, TileMaterial::Water);
        }
        scene.add(Entity3d::block(Vec3::new(-3.5, 0.5, -2.5), Vec3::ONE));
        scene.add(Entity3d::block(Vec3::new(-4.5, 0.5, -2.5), Vec3::ONE));
        scene.add(Entity3d::block(Vec3::new(-4.0, 1.5, -2.5), Vec3::ONE));
        scene.add(Entity3d::player(Vec3::new(0.5, MODEL_SIZE.y * 0.5, 0.5)));
        scene
    }

    pub fn tile(&self, x: i32, z: i32) -> Option<&Tile> {
        self.tiles.iter().find(|t| t.x == x && t.z == z)
    }

    pub fn set_tile(&mut self, x: i32, z: i32, height: i32, material: TileMaterial) {
        let height = height.clamp(-4, MAX_TILE_HEIGHT);
        match self.tiles.iter_mut().find(|t| t.x == x && t.z == z) {
            Some(tile) => {
                tile.height = height;
                tile.material = material;
            }
            None => self.tiles.push(Tile {
                x,
                z,
                height,
                material,
            }),
        }
    }

    pub fn remove_tile(&mut self, x: i32, z: i32) -> bool {
        let before = self.tiles.len();
        self.tiles.retain(|t| t.x != x || t.z != z);
        self.tiles.len() != before
    }

    pub fn next_id(&self) -> u64 {
        self.entities
            .iter()
            .map(|e| e.id)
            .max()
            .map_or(1, |id| id + 1)
    }

    pub fn add(&mut self, mut entity: Entity3d) -> u64 {
        entity.id = self.next_id();
        let id = entity.id;
        self.entities.push(entity);
        id
    }

    pub fn get(&self, id: u64) -> Option<&Entity3d> {
        self.entities.iter().find(|e| e.id == id)
    }

    pub fn get_mut(&mut self, id: u64) -> Option<&mut Entity3d> {
        self.entities.iter_mut().find(|e| e.id == id)
    }

    pub fn remove(&mut self, id: u64) -> Option<Entity3d> {
        let index = self.entities.iter().position(|e| e.id == id)?;
        self.rules.forget_entity(id);
        Some(self.entities.remove(index))
    }

    pub fn items(&self) -> Vec<String> {
        crate::item_names(self.entities.iter().filter_map(|e| e.role.as_ref()))
    }

    pub fn arrival_names(&self) -> Vec<String> {
        let mut names: Vec<String> = self
            .entities
            .iter()
            .filter(|e| e.role == Some(Role::Arrival))
            .map(|e| e.name.trim().to_string())
            .filter(|n| !n.is_empty())
            .collect();
        names.sort();
        names.dedup();
        names
    }

    pub fn arrival(&self, name: &str) -> Option<&Entity3d> {
        self.entities
            .iter()
            .find(|e| e.role == Some(Role::Arrival) && e.name.trim() == name.trim())
    }

    pub fn rename_scene(&mut self, from: &str, to: &str) -> bool {
        let mut changed = false;
        for entity in &mut self.entities {
            if let Some(Role::Door(door)) = &mut entity.role {
                changed |= door.rename_scene(from, to);
            }
        }
        changed
    }

    pub fn player(&self) -> Option<&Entity3d> {
        self.entities
            .iter()
            .find(|e| matches!(e.kind, EntityKind::Player(_)))
    }
}

impl Entity3d {
    pub fn block(position: Vec3, size: Vec3) -> Self {
        Self {
            id: 0,
            name: "Box".into(),
            position,
            size,
            color: TileMaterial::Wood.color(),
            character: None,
            motions: MotionSet::default(),
            kind: EntityKind::Block,
            role: None,
        }
    }

    pub fn player(position: Vec3) -> Self {
        Self {
            id: 0,
            name: "Player".into(),
            position,
            size: MODEL_SIZE,
            color: [1.0, 1.0, 1.0],
            character: Some(CharacterLook::default()),
            motions: MotionSet::default(),
            kind: EntityKind::Player(PlayerSettings::default_3d()),
            role: None,
        }
    }

    pub fn npc(position: Vec3, look: CharacterLook) -> Self {
        Self {
            id: 0,
            name: "Character".into(),
            position,
            size: MODEL_SIZE,
            color: [1.0, 1.0, 1.0],
            character: Some(look),
            motions: MotionSet::default(),
            kind: EntityKind::Decor,
            role: None,
        }
    }

    pub fn rival(position: Vec3, look: CharacterLook) -> Self {
        Self {
            name: "Rival".into(),
            role: Some(Role::Rival(Rival::default())),
            ..Self::npc(position, look)
        }
    }

    pub fn pickup(position: Vec3) -> Self {
        Self {
            id: 0,
            name: "Supplies".into(),
            position,
            size: Vec3::splat(PICKUP_SIZE),
            color: [0.95, 0.78, 0.25],
            character: None,
            motions: MotionSet::default(),
            kind: EntityKind::Decor,
            role: Some(Role::Pickup(Pickup::default())),
        }
    }

    pub fn trigger(position: Vec3, text: &str) -> Self {
        let mut trigger = Trigger::default();
        trigger.message.text = text.to_string();
        Self {
            id: 0,
            name: "Trigger".into(),
            position,
            size: Vec3::new(1.0, 2.0, 1.0),
            color: [0.65, 0.45, 0.95],
            character: None,
            motions: MotionSet::default(),
            kind: EntityKind::Decor,
            role: Some(Role::Trigger(trigger)),
        }
    }

    pub fn door(position: Vec3, scene: &str) -> Self {
        Self {
            id: 0,
            name: "Door".into(),
            position,
            size: Vec3::new(1.0, 2.0, 1.0),
            color: [0.95, 0.6, 0.25],
            character: None,
            motions: MotionSet::default(),
            kind: EntityKind::Decor,
            role: Some(Role::Door(Door {
                scene: scene.to_string(),
                ..Door::default()
            })),
        }
    }

    pub fn arrival(position: Vec3, name: &str) -> Self {
        Self {
            id: 0,
            name: name.to_string(),
            position,
            size: Vec3::new(1.0, 0.2, 1.0),
            color: [0.35, 0.85, 0.55],
            character: None,
            motions: MotionSet::default(),
            kind: EntityKind::Decor,
            role: Some(Role::Arrival),
        }
    }

    pub fn is_area(&self) -> bool {
        self.role.as_ref().is_some_and(Role::is_area)
    }

    pub fn min(&self) -> Vec3 {
        self.position - self.size * 0.5
    }

    pub fn max(&self) -> Vec3 {
        self.position + self.size * 0.5
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_tile_replaces_existing_tiles() {
        let mut scene = Scene3d::default();
        scene.set_tile(1, 2, 0, TileMaterial::Grass);
        scene.set_tile(1, 2, 3, TileMaterial::Stone);
        assert_eq!(scene.tiles.len(), 1);
        assert_eq!(scene.tile(1, 2).unwrap().height, 3);
        assert!(scene.remove_tile(1, 2));
        assert!(scene.tile(1, 2).is_none());
    }

    #[test]
    fn tile_bounds_follow_height() {
        let tile = Tile {
            x: 2,
            z: -1,
            height: 2,
            material: TileMaterial::Stone,
        };
        assert_eq!(tile.max(), Vec3::new(3.0, 1.0, 0.0));
        assert_eq!(tile.min(), Vec3::new(2.0, TILE_BASE, -1.0));
    }

    #[test]
    fn starter_player_stands_on_the_ground() {
        let scene = Scene3d::starter();
        let player = scene.player().unwrap();
        assert!(player.min().y.abs() < 1e-5);
    }

    #[test]
    fn round_trips_through_json() {
        let scene = Scene3d::starter();
        let json = serde_json::to_string(&scene).unwrap();
        assert_eq!(serde_json::from_str::<Scene3d>(&json).unwrap(), scene);
    }
}
