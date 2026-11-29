use serde::{Deserialize, Serialize};
use strator_library::motion::{Motion, MotionRef, MotionSet};

use crate::names::unique_name;

pub const MOTIONS_FILE: &str = "motions.json";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SavedMotion {
    pub id: u64,
    pub motion: Motion,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct MotionLibrary {
    pub motions: Vec<SavedMotion>,
}

impl MotionLibrary {
    pub fn add(&mut self, mut motion: Motion) -> u64 {
        let id = self.motions.iter().map(|m| m.id).max().unwrap_or(0) + 1;
        motion.name = self.unique_name(&motion.name);
        motion.sort();
        self.motions.push(SavedMotion { id, motion });
        id
    }

    pub fn get(&self, id: u64) -> Option<&Motion> {
        self.motions.iter().find(|m| m.id == id).map(|m| &m.motion)
    }

    pub fn get_mut(&mut self, id: u64) -> Option<&mut Motion> {
        self.motions
            .iter_mut()
            .find(|m| m.id == id)
            .map(|m| &mut m.motion)
    }

    pub fn remove(&mut self, id: u64) -> Option<Motion> {
        let index = self.motions.iter().position(|m| m.id == id)?;
        Some(self.motions.remove(index).motion)
    }

    pub fn rename(&mut self, id: u64, name: &str) {
        let name = unique_name(name, "Movement", |taken| {
            self.motions
                .iter()
                .any(|m| m.id != id && m.motion.name == taken)
        });
        if let Some(motion) = self.get_mut(id) {
            motion.name = name;
        }
    }

    pub fn unique_name(&self, base: &str) -> String {
        unique_name(base, "Movement", |name| {
            self.motions.iter().any(|m| m.motion.name == name)
        })
    }

    pub fn find_same(&self, motion: &Motion) -> Option<u64> {
        self.motions
            .iter()
            .find(|m| {
                m.motion.duration == motion.duration
                    && m.motion.looping == motion.looping
                    && m.motion.keys == motion.keys
            })
            .map(|m| m.id)
    }

    pub fn copy_into(&self, id: u64, target: &mut MotionLibrary) -> Option<u64> {
        let motion = self.get(id)?;
        Some(
            target
                .find_same(motion)
                .unwrap_or_else(|| target.add(motion.clone())),
        )
    }

    pub fn copy_set_into(&self, set: &MotionSet, target: &mut MotionLibrary) -> MotionSet {
        let mut remap = |motion: &MotionRef| match motion {
            MotionRef::Project(id) => self
                .copy_into(*id, target)
                .map(MotionRef::Project)
                .unwrap_or_else(|| MotionRef::Builtin("idle".into())),
            builtin => builtin.clone(),
        };
        MotionSet {
            slots: set.slots.iter().map(|(k, v)| (*k, remap(v))).collect(),
            custom: set
                .custom
                .iter()
                .map(|(k, v)| (k.clone(), remap(v)))
                .collect(),
        }
    }

    pub fn forget(&self, set: &mut MotionSet, id: u64) {
        let gone = MotionRef::Project(id);
        set.slots.retain(|_, motion| *motion != gone);
        set.custom.retain(|_, motion| *motion != gone);
    }
}

#[cfg(test)]
mod tests {
    use strator_library::motion::{self, Slot};

    use super::*;

    fn walk() -> Motion {
        motion::builtin("walk").unwrap().clone()
    }

    #[test]
    fn gives_unique_names() {
        let mut library = MotionLibrary::default();
        let a = library.add(walk());
        let b = library.add(walk());
        assert_ne!(a, b);
        assert_eq!(library.get(b).unwrap().name, "Walk 2");
        library.rename(b, "Walk");
        assert_eq!(library.get(b).unwrap().name, "Walk 2");
        library.rename(b, "Stroll");
        assert_eq!(library.get(b).unwrap().name, "Stroll");
    }

    #[test]
    fn copies_a_motion_set_with_new_ids() {
        let mut from = MotionLibrary::default();
        from.add(walk());
        let mut jump = motion::builtin("jump").unwrap().clone();
        jump.name = "Big jump".into();
        let id = from.add(jump);
        let mut set = MotionSet::default();
        set.slots.insert(Slot::Jump, MotionRef::Project(id));
        set.slots
            .insert(Slot::Idle, MotionRef::Builtin("wave".into()));

        let mut to = MotionLibrary::default();
        let copied = from.copy_set_into(&set, &mut to);
        let MotionRef::Project(new_id) = copied.get(Slot::Jump) else {
            panic!("jump stays a project motion");
        };
        assert_eq!(to.get(new_id).unwrap().name, "Big jump");
        assert_eq!(copied.get(Slot::Idle), MotionRef::Builtin("wave".into()));

        let again = from.copy_set_into(&set, &mut to);
        assert_eq!(again, copied);
        assert_eq!(to.motions.len(), 1);
    }

    #[test]
    fn forgets_a_removed_motion() {
        let mut library = MotionLibrary::default();
        let id = library.add(walk());
        let mut set = MotionSet::default();
        set.slots.insert(Slot::Walk, MotionRef::Project(id));
        library.forget(&mut set, id);
        assert!(set.is_default());
    }
}
