use std::collections::BTreeMap;
use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

use crate::model::{BONE_COUNT, Bone};

pub type Angles = [f32; 3];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Key {
    pub time: f32,
    #[serde(default)]
    pub lift: f32,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub bones: BTreeMap<Bone, Angles>,
}

impl Key {
    pub fn new(time: f32) -> Self {
        Self {
            time,
            lift: 0.0,
            bones: BTreeMap::new(),
        }
    }

    pub fn angles(&self, bone: Bone) -> Angles {
        self.bones.get(&bone).copied().unwrap_or_default()
    }

    pub fn set(&mut self, bone: Bone, angles: Angles) {
        let angles = angles.map(|a| a + 0.0);
        if angles == [0.0; 3] {
            self.bones.remove(&bone);
        } else {
            self.bones.insert(bone, angles);
        }
    }

    pub fn from_pose(time: f32, pose: &Pose) -> Self {
        let mut key = Key::new(time);
        key.lift = pose.lift;
        for bone in Bone::ALL {
            key.set(bone, pose.bones[bone.index()]);
        }
        key
    }

    fn pose(&self) -> Pose {
        let mut pose = Pose {
            lift: self.lift,
            ..Pose::default()
        };
        for (bone, angles) in &self.bones {
            pose.bones[bone.index()] = *angles;
        }
        pose
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Pose {
    pub lift: f32,
    pub bones: [Angles; BONE_COUNT],
}

impl Pose {
    pub fn lerp(&self, other: &Pose, t: f32) -> Pose {
        let mix = |a: f32, b: f32| a + (b - a) * t;
        let mut out = Pose {
            lift: mix(self.lift, other.lift),
            ..Pose::default()
        };
        for i in 0..BONE_COUNT {
            for axis in 0..3 {
                out.bones[i][axis] = mix(self.bones[i][axis], other.bones[i][axis]);
            }
        }
        out
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Motion {
    pub name: String,
    pub duration: f32,
    #[serde(default = "looping_default")]
    pub looping: bool,
    pub keys: Vec<Key>,
}

fn looping_default() -> bool {
    true
}

fn ease(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

impl Motion {
    pub const MIN_DURATION: f32 = 0.05;

    pub fn duration(&self) -> f32 {
        self.duration.max(Self::MIN_DURATION)
    }

    pub fn sort(&mut self) {
        self.keys.sort_by(|a, b| a.time.total_cmp(&b.time));
    }

    pub fn sample(&self, time: f32) -> Pose {
        let duration = self.duration();
        let mut keys: Vec<&Key> = self.keys.iter().collect();
        keys.sort_by(|a, b| a.time.total_cmp(&b.time));
        let (Some(first), Some(last)) = (keys.first(), keys.last()) else {
            return Pose::default();
        };
        if keys.len() == 1 {
            return first.pose();
        }
        let t = if self.looping {
            time.rem_euclid(duration)
        } else {
            time.clamp(0.0, duration)
        };
        if t < first.time {
            if !self.looping {
                return first.pose();
            }
            let span = first.time + duration - last.time;
            let local = (t + duration - last.time) / span.max(1e-5);
            return last.pose().lerp(&first.pose(), ease(local.clamp(0.0, 1.0)));
        }
        for pair in keys.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            if t >= a.time && t <= b.time {
                let span = (b.time - a.time).max(1e-5);
                return a.pose().lerp(&b.pose(), ease((t - a.time) / span));
            }
        }
        if !self.looping {
            return last.pose();
        }
        let span = first.time + duration - last.time;
        let local = (t - last.time) / span.max(1e-5);
        last.pose().lerp(&first.pose(), ease(local.clamp(0.0, 1.0)))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Slot {
    Idle,
    Walk,
    Run,
    Jump,
    Fall,
    Land,
}

impl Slot {
    pub const ALL: [Slot; 6] = [
        Slot::Idle,
        Slot::Walk,
        Slot::Run,
        Slot::Jump,
        Slot::Fall,
        Slot::Land,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Slot::Idle => "idle",
            Slot::Walk => "walk",
            Slot::Run => "run",
            Slot::Jump => "jump",
            Slot::Fall => "fall",
            Slot::Land => "land",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(tag = "source", content = "id", rename_all = "snake_case")]
pub enum MotionRef {
    Builtin(String),
    Project(u64),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct MotionSet {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub slots: BTreeMap<Slot, MotionRef>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub custom: BTreeMap<String, MotionRef>,
}

impl MotionSet {
    pub fn is_default(&self) -> bool {
        self.slots.is_empty() && self.custom.is_empty()
    }

    pub fn get(&self, slot: Slot) -> MotionRef {
        self.slots
            .get(&slot)
            .cloned()
            .unwrap_or_else(|| MotionRef::Builtin(slot.id().to_string()))
    }
}

pub fn builtin(id: &str) -> Option<&'static Motion> {
    BUILTINS.iter().find(|(key, _)| *key == id).map(|(_, m)| m)
}

pub fn builtins() -> impl Iterator<Item = (&'static str, &'static Motion)> {
    BUILTINS.iter().map(|(id, m)| (*id, m))
}

fn key(time: f32, lift: f32, bones: &[(Bone, Angles)]) -> Key {
    let mut key = Key::new(time);
    key.lift = lift;
    for (bone, angles) in bones {
        key.set(*bone, *angles);
    }
    key
}

fn mirrored(time: f32, source: &Key) -> Key {
    let mut key = Key::new(time);
    key.lift = source.lift;
    for (bone, angles) in &source.bones {
        key.set(bone.mirror(), [angles[0], -angles[1], -angles[2]]);
    }
    key
}

fn motion(name: &str, duration: f32, looping: bool, keys: Vec<Key>) -> Motion {
    Motion {
        name: name.to_string(),
        duration,
        looping,
        keys,
    }
}

fn stride(
    duration: f32,
    leg: f32,
    knee: f32,
    arm: f32,
    elbow: f32,
    lean: f32,
    bounce: f32,
) -> Motion {
    use Bone::*;
    let contact = key(
        0.0,
        0.0,
        &[
            (Torso, [lean, 0.0, 0.0]),
            (UpperLegLeft, [-leg, 0.0, 0.0]),
            (LowerLegLeft, [knee * 0.2, 0.0, 0.0]),
            (UpperLegRight, [leg, 0.0, 0.0]),
            (LowerLegRight, [knee * 0.6, 0.0, 0.0]),
            (UpperArmLeft, [arm, 0.0, 4.0]),
            (LowerArmLeft, [-elbow, 0.0, 0.0]),
            (UpperArmRight, [-arm, 0.0, -4.0]),
            (LowerArmRight, [-elbow, 0.0, 0.0]),
        ],
    );
    let passing = key(
        duration * 0.25,
        bounce,
        &[
            (Torso, [lean, 0.0, 0.0]),
            (UpperLegLeft, [0.0, 0.0, 0.0]),
            (LowerLegLeft, [knee * 0.1, 0.0, 0.0]),
            (UpperLegRight, [-leg * 0.3, 0.0, 0.0]),
            (LowerLegRight, [knee, 0.0, 0.0]),
            (UpperArmLeft, [0.0, 0.0, 4.0]),
            (LowerArmLeft, [-elbow, 0.0, 0.0]),
            (UpperArmRight, [0.0, 0.0, -4.0]),
            (LowerArmRight, [-elbow, 0.0, 0.0]),
        ],
    );
    let half = duration * 0.5;
    let keys = vec![
        contact.clone(),
        passing.clone(),
        mirrored(half, &contact),
        mirrored(half + duration * 0.25, &passing),
    ];
    motion("", duration, true, keys)
}

static BUILTINS: LazyLock<Vec<(&'static str, Motion)>> = LazyLock::new(|| {
    use Bone::*;
    let idle = motion(
        "Idle",
        2.4,
        true,
        vec![
            key(
                0.0,
                0.0,
                &[
                    (UpperArmLeft, [0.0, 0.0, 4.0]),
                    (UpperArmRight, [0.0, 0.0, -4.0]),
                    (LowerArmLeft, [-6.0, 0.0, 0.0]),
                    (LowerArmRight, [-6.0, 0.0, 0.0]),
                ],
            ),
            key(
                1.2,
                -0.01,
                &[
                    (Torso, [2.0, 0.0, 0.0]),
                    (Head, [-2.0, 0.0, 0.0]),
                    (UpperArmLeft, [0.0, 0.0, 6.0]),
                    (UpperArmRight, [0.0, 0.0, -6.0]),
                    (LowerArmLeft, [-9.0, 0.0, 0.0]),
                    (LowerArmRight, [-9.0, 0.0, 0.0]),
                ],
            ),
        ],
    );
    let mut walk = stride(0.9, 26.0, 40.0, 22.0, 14.0, 3.0, 0.03);
    walk.name = "Walk".into();
    let mut run = stride(0.6, 42.0, 85.0, 40.0, 80.0, 12.0, 0.07);
    run.name = "Run".into();
    let jump_pose = [
        (Torso, [-6.0, 0.0, 0.0]),
        (Head, [-8.0, 0.0, 0.0]),
        (UpperArmLeft, [-150.0, 0.0, 10.0]),
        (UpperArmRight, [-150.0, 0.0, -10.0]),
        (LowerArmLeft, [-15.0, 0.0, 0.0]),
        (LowerArmRight, [-15.0, 0.0, 0.0]),
        (UpperLegLeft, [-35.0, 0.0, 0.0]),
        (LowerLegLeft, [50.0, 0.0, 0.0]),
        (UpperLegRight, [10.0, 0.0, 0.0]),
        (LowerLegRight, [25.0, 0.0, 0.0]),
    ];
    let jump = motion(
        "Jump",
        0.3,
        false,
        vec![key(0.0, 0.0, &[]), key(0.3, 0.0, &jump_pose)],
    );
    let fall = motion(
        "Fall",
        0.8,
        true,
        vec![
            key(
                0.0,
                0.0,
                &[
                    (UpperArmLeft, [-20.0, 0.0, 70.0]),
                    (UpperArmRight, [-20.0, 0.0, -70.0]),
                    (LowerArmLeft, [-20.0, 0.0, 0.0]),
                    (LowerArmRight, [-20.0, 0.0, 0.0]),
                    (UpperLegLeft, [-15.0, 0.0, 0.0]),
                    (LowerLegLeft, [25.0, 0.0, 0.0]),
                    (UpperLegRight, [10.0, 0.0, 0.0]),
                    (LowerLegRight, [15.0, 0.0, 0.0]),
                ],
            ),
            key(
                0.4,
                0.0,
                &[
                    (UpperArmLeft, [-30.0, 0.0, 80.0]),
                    (UpperArmRight, [-30.0, 0.0, -80.0]),
                    (LowerArmLeft, [-30.0, 0.0, 0.0]),
                    (LowerArmRight, [-30.0, 0.0, 0.0]),
                    (UpperLegLeft, [5.0, 0.0, 0.0]),
                    (LowerLegLeft, [15.0, 0.0, 0.0]),
                    (UpperLegRight, [-15.0, 0.0, 0.0]),
                    (LowerLegRight, [25.0, 0.0, 0.0]),
                ],
            ),
        ],
    );
    let land = motion(
        "Land",
        0.3,
        false,
        vec![
            key(
                0.0,
                -0.14,
                &[
                    (Torso, [18.0, 0.0, 0.0]),
                    (Head, [-10.0, 0.0, 0.0]),
                    (UpperArmLeft, [-25.0, 0.0, 20.0]),
                    (UpperArmRight, [-25.0, 0.0, -20.0]),
                    (LowerArmLeft, [-20.0, 0.0, 0.0]),
                    (LowerArmRight, [-20.0, 0.0, 0.0]),
                    (UpperLegLeft, [-45.0, 0.0, 0.0]),
                    (LowerLegLeft, [75.0, 0.0, 0.0]),
                    (UpperLegRight, [-45.0, 0.0, 0.0]),
                    (LowerLegRight, [75.0, 0.0, 0.0]),
                ],
            ),
            key(0.3, 0.0, &[]),
        ],
    );
    let wave_up = |angle: f32| {
        [
            (UpperArmRight, [0.0, 0.0, -155.0]),
            (LowerArmRight, [0.0, 0.0, angle]),
            (UpperArmLeft, [0.0, 0.0, 4.0]),
            (Head, [0.0, -8.0, 0.0]),
        ]
    };
    let wave = motion(
        "Wave",
        1.0,
        true,
        vec![
            key(0.0, 0.0, &wave_up(-25.0)),
            key(0.5, 0.0, &wave_up(25.0)),
        ],
    );
    vec![
        ("idle", idle),
        ("walk", walk),
        ("run", run),
        ("jump", jump),
        ("fall", fall),
        ("land", land),
        ("wave", wave),
    ]
});

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_slot_has_a_builtin() {
        for slot in Slot::ALL {
            let motion = builtin(slot.id()).expect("built-in motion");
            assert!(!motion.keys.is_empty());
            assert!(motion.keys.iter().all(|k| k.time <= motion.duration));
        }
    }

    #[test]
    fn samples_keys_exactly() {
        let walk = builtin("walk").unwrap();
        let pose = walk.sample(0.0);
        assert_eq!(pose, walk.keys[0].pose());
    }

    #[test]
    fn looping_motions_wrap() {
        let walk = builtin("walk").unwrap();
        let a = walk.sample(0.1);
        let b = walk.sample(0.1 + walk.duration * 3.0);
        for i in 0..BONE_COUNT {
            for axis in 0..3 {
                assert!((a.bones[i][axis] - b.bones[i][axis]).abs() < 1e-3);
            }
        }
    }

    #[test]
    fn single_motions_hold_the_last_key() {
        let jump = builtin("jump").unwrap();
        assert_eq!(jump.sample(10.0), jump.keys.last().unwrap().pose());
    }

    #[test]
    fn walk_steps_alternate_legs() {
        let walk = builtin("walk").unwrap();
        let first = walk.sample(0.0).bones[Bone::UpperLegLeft.index()][0];
        let half = walk.sample(walk.duration * 0.5).bones[Bone::UpperLegLeft.index()][0];
        assert!(first < 0.0 && half > 0.0);
    }

    #[test]
    fn stores_no_negative_zero() {
        let mut key = Key::new(0.0);
        key.set(Bone::Head, [10.0, -0.0, -0.0]);
        assert!(key.angles(Bone::Head)[1].is_sign_positive());
    }

    #[test]
    fn missing_slots_use_the_builtin_motion() {
        let set = MotionSet::default();
        assert_eq!(set.get(Slot::Run), MotionRef::Builtin("run".into()));
        assert!(set.is_default());
    }

    #[test]
    fn motion_round_trips_through_json() {
        let walk = builtin("walk").unwrap();
        let text = serde_json::to_string(walk).unwrap();
        let back: Motion = serde_json::from_str(&text).unwrap();
        assert_eq!(&back, walk);
    }
}
