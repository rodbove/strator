use glam::Vec2;
use serde::{Deserialize, Serialize};
use strator_library::character::CharacterLook;

pub const CHARACTER_SIZE: Vec2 = Vec2::new(16.0, 42.0);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Scene2d {
    pub gravity: f32,
    pub background: [f32; 3],
    pub grid: f32,
    pub entities: Vec<Entity2d>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Entity2d {
    pub id: u64,
    pub name: String,
    pub position: Vec2,
    pub size: Vec2,
    pub color: [f32; 3],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sprite: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub character: Option<CharacterLook>,
    pub kind: EntityKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum EntityKind {
    Block,
    Decor,
    Player(PlayerSettings),
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PlayerSettings {
    pub speed: f32,
    pub jump_speed: f32,
}

impl PlayerSettings {
    pub fn default_3d() -> Self {
        Self {
            speed: 4.5,
            jump_speed: 8.5,
        }
    }
}

impl Default for PlayerSettings {
    fn default() -> Self {
        Self {
            speed: 320.0,
            jump_speed: 720.0,
        }
    }
}

impl Default for Scene2d {
    fn default() -> Self {
        Self {
            gravity: 2000.0,
            background: [0.12, 0.13, 0.17],
            grid: 32.0,
            entities: Vec::new(),
        }
    }
}

impl EntityKind {
    pub fn label(&self) -> &'static str {
        match self {
            EntityKind::Block => "Block",
            EntityKind::Decor => "Decor",
            EntityKind::Player(_) => "Player",
        }
    }

    pub fn is_solid(&self) -> bool {
        matches!(self, EntityKind::Block)
    }
}

impl Scene2d {
    pub fn starter() -> Self {
        let mut scene = Self::default();
        scene.add(Entity2d::block(
            Vec2::new(0.0, -224.0),
            Vec2::new(1024.0, 64.0),
        ));
        scene.add(Entity2d::block(
            Vec2::new(192.0, -96.0),
            Vec2::new(192.0, 32.0),
        ));
        scene.add(Entity2d::block(
            Vec2::new(-224.0, 0.0),
            Vec2::new(128.0, 32.0),
        ));
        scene.add(Entity2d::player(Vec2::new(-320.0, -171.0)));
        scene
    }

    pub fn next_id(&self) -> u64 {
        self.entities
            .iter()
            .map(|e| e.id)
            .max()
            .map_or(1, |id| id + 1)
    }

    pub fn add(&mut self, mut entity: Entity2d) -> u64 {
        entity.id = self.next_id();
        let id = entity.id;
        self.entities.push(entity);
        id
    }

    pub fn get(&self, id: u64) -> Option<&Entity2d> {
        self.entities.iter().find(|e| e.id == id)
    }

    pub fn get_mut(&mut self, id: u64) -> Option<&mut Entity2d> {
        self.entities.iter_mut().find(|e| e.id == id)
    }

    pub fn remove(&mut self, id: u64) -> Option<Entity2d> {
        let index = self.entities.iter().position(|e| e.id == id)?;
        Some(self.entities.remove(index))
    }

    pub fn player(&self) -> Option<&Entity2d> {
        self.entities
            .iter()
            .find(|e| matches!(e.kind, EntityKind::Player(_)))
    }

    pub fn topmost_at(&self, point: Vec2) -> Option<u64> {
        self.entities
            .iter()
            .rev()
            .find(|e| e.contains(point))
            .map(|e| e.id)
    }

    pub fn uses_sprite(&self, asset: &str) -> bool {
        self.entities
            .iter()
            .any(|e| e.sprite.as_deref() == Some(asset))
    }
}

impl Entity2d {
    pub fn block(position: Vec2, size: Vec2) -> Self {
        Self {
            id: 0,
            name: "Block".into(),
            position,
            size,
            color: [0.42, 0.45, 0.52],
            sprite: None,
            character: None,
            kind: EntityKind::Block,
        }
    }

    pub fn decor(position: Vec2, size: Vec2, sprite: Option<String>) -> Self {
        Self {
            id: 0,
            name: sprite.clone().unwrap_or_else(|| "Decor".into()),
            position,
            size,
            color: [1.0, 1.0, 1.0],
            sprite,
            character: None,
            kind: EntityKind::Decor,
        }
    }

    pub fn player(position: Vec2) -> Self {
        Self {
            id: 0,
            name: "Player".into(),
            position,
            size: CHARACTER_SIZE,
            color: [1.0, 1.0, 1.0],
            sprite: None,
            character: Some(CharacterLook::default()),
            kind: EntityKind::Player(PlayerSettings::default()),
        }
    }

    pub fn npc(position: Vec2, look: CharacterLook) -> Self {
        Self {
            id: 0,
            name: "Character".into(),
            position,
            size: CHARACTER_SIZE,
            color: [1.0, 1.0, 1.0],
            sprite: None,
            character: Some(look),
            kind: EntityKind::Decor,
        }
    }

    pub fn min(&self) -> Vec2 {
        self.position - self.size * 0.5
    }

    pub fn max(&self) -> Vec2 {
        self.position + self.size * 0.5
    }

    pub fn contains(&self, point: Vec2) -> bool {
        let (min, max) = (self.min(), self.max());
        point.x >= min.x && point.x <= max.x && point.y >= min.y && point.y <= max.y
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn assigns_unique_ids() {
        let mut scene = Scene2d::default();
        let a = scene.add(Entity2d::block(Vec2::ZERO, Vec2::ONE));
        let b = scene.add(Entity2d::block(Vec2::ZERO, Vec2::ONE));
        assert_ne!(a, b);
    }

    #[test]
    fn picks_the_last_entity_under_the_point() {
        let mut scene = Scene2d::default();
        scene.add(Entity2d::block(Vec2::ZERO, Vec2::splat(10.0)));
        let top = scene.add(Entity2d::block(Vec2::ZERO, Vec2::splat(4.0)));
        assert_eq!(scene.topmost_at(Vec2::ZERO), Some(top));
        assert_eq!(scene.topmost_at(Vec2::new(100.0, 0.0)), None);
    }

    #[test]
    fn round_trips_through_json() {
        let scene = Scene2d::starter();
        let json = serde_json::to_string(&scene).unwrap();
        assert_eq!(serde_json::from_str::<Scene2d>(&json).unwrap(), scene);
    }

    #[test]
    fn starter_has_one_player() {
        assert!(Scene2d::starter().player().is_some());
    }
}
