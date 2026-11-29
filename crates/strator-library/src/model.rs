use crate::character::CharacterLook;

pub const MODEL_HEIGHT: f32 = 1.86;

type Rgb = [u8; 3];

const EYE: Rgb = [30, 24, 34];
const WHITE: Rgb = [238, 238, 238];

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum Bone {
    Hips,
    Torso,
    Head,
    UpperArmLeft,
    LowerArmLeft,
    UpperArmRight,
    LowerArmRight,
    UpperLegLeft,
    LowerLegLeft,
    UpperLegRight,
    LowerLegRight,
}

pub const BONE_COUNT: usize = 11;

const ELBOW: f32 = 0.31;
const KNEE: f32 = 0.42;

impl Bone {
    pub const ALL: [Bone; BONE_COUNT] = [
        Bone::Hips,
        Bone::Torso,
        Bone::Head,
        Bone::UpperArmLeft,
        Bone::LowerArmLeft,
        Bone::UpperArmRight,
        Bone::LowerArmRight,
        Bone::UpperLegLeft,
        Bone::LowerLegLeft,
        Bone::UpperLegRight,
        Bone::LowerLegRight,
    ];

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn parent(self) -> Option<Bone> {
        match self {
            Bone::Hips => None,
            Bone::Torso | Bone::UpperLegLeft | Bone::UpperLegRight => Some(Bone::Hips),
            Bone::Head | Bone::UpperArmLeft | Bone::UpperArmRight => Some(Bone::Torso),
            Bone::LowerArmLeft => Some(Bone::UpperArmLeft),
            Bone::LowerArmRight => Some(Bone::UpperArmRight),
            Bone::LowerLegLeft => Some(Bone::UpperLegLeft),
            Bone::LowerLegRight => Some(Bone::UpperLegRight),
        }
    }

    pub fn mirror(self) -> Bone {
        match self {
            Bone::UpperArmLeft => Bone::UpperArmRight,
            Bone::UpperArmRight => Bone::UpperArmLeft,
            Bone::LowerArmLeft => Bone::LowerArmRight,
            Bone::LowerArmRight => Bone::LowerArmLeft,
            Bone::UpperLegLeft => Bone::UpperLegRight,
            Bone::UpperLegRight => Bone::UpperLegLeft,
            Bone::LowerLegLeft => Bone::LowerLegRight,
            Bone::LowerLegRight => Bone::LowerLegLeft,
            other => other,
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Bone::Hips => "hips",
            Bone::Torso => "torso",
            Bone::Head => "head",
            Bone::UpperArmLeft => "upper_arm_left",
            Bone::LowerArmLeft => "lower_arm_left",
            Bone::UpperArmRight => "upper_arm_right",
            Bone::LowerArmRight => "lower_arm_right",
            Bone::UpperLegLeft => "upper_leg_left",
            Bone::LowerLegLeft => "lower_leg_left",
            Bone::UpperLegRight => "upper_leg_right",
            Bone::LowerLegRight => "lower_leg_right",
        }
    }

    pub fn pivot(self) -> [f32; 3] {
        match self {
            Bone::Hips => [0.0, 0.94, 0.0],
            Bone::Torso => [0.0, 1.04, 0.0],
            Bone::Head => [0.0, 1.56, 0.0],
            Bone::UpperArmLeft => [0.235, 1.47, 0.0],
            Bone::LowerArmLeft => [0.235, 1.47 - ELBOW, 0.0],
            Bone::UpperArmRight => [-0.235, 1.47, 0.0],
            Bone::LowerArmRight => [-0.235, 1.47 - ELBOW, 0.0],
            Bone::UpperLegLeft => [0.095, 0.94, 0.0],
            Bone::LowerLegLeft => [0.095, 0.94 - KNEE, 0.0],
            Bone::UpperLegRight => [-0.095, 0.94, 0.0],
            Bone::LowerLegRight => [-0.095, 0.94 - KNEE, 0.0],
        }
    }

    pub fn local_pivot(self) -> [f32; 3] {
        let own = self.pivot();
        let parent = self.parent().map_or([0.0; 3], Bone::pivot);
        [own[0] - parent[0], own[1] - parent[1], own[2] - parent[2]]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Seg {
    Body,
    Head,
    ArmLeft,
    ArmRight,
    LegLeft,
    LegRight,
}

impl Seg {
    fn pivot(self) -> [f32; 3] {
        match self {
            Seg::Body => [0.0, 0.0, 0.0],
            Seg::Head => Bone::Head.pivot(),
            Seg::ArmLeft => Bone::UpperArmLeft.pivot(),
            Seg::ArmRight => Bone::UpperArmRight.pivot(),
            Seg::LegLeft => Bone::UpperLegLeft.pivot(),
            Seg::LegRight => Bone::UpperLegRight.pivot(),
        }
    }

    fn split(self) -> Option<(Bone, Bone, f32)> {
        match self {
            Seg::ArmLeft => Some((Bone::UpperArmLeft, Bone::LowerArmLeft, ELBOW)),
            Seg::ArmRight => Some((Bone::UpperArmRight, Bone::LowerArmRight, ELBOW)),
            Seg::LegLeft => Some((Bone::UpperLegLeft, Bone::LowerLegLeft, KNEE)),
            Seg::LegRight => Some((Bone::UpperLegRight, Bone::LowerLegRight, KNEE)),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Piece {
    pub bone: Bone,
    pub center: [f32; 3],
    pub size: [f32; 3],
    pub color: Rgb,
}

const ARM_LENGTH: f32 = 0.62;
const ARM: [f32; 2] = [0.11, 0.12];
const LEG_LENGTH: f32 = 0.84;
const LEG: [f32; 2] = [0.15, 0.16];

struct Builder {
    pieces: Vec<(Seg, [f32; 3], [f32; 3], Rgb)>,
}

impl Builder {
    fn add(&mut self, bone: Seg, center: [f32; 3], size: [f32; 3], color: Rgb) {
        self.pieces.push((bone, center, size, color));
    }

    fn rig(self) -> Vec<Piece> {
        let mut out = Vec::with_capacity(self.pieces.len() + 8);
        for (seg, center, size, color) in self.pieces {
            let pivot = seg.pivot();
            let absolute = [
                pivot[0] + center[0],
                pivot[1] + center[1],
                pivot[2] + center[2],
            ];
            let place = |bone: Bone, center_y: f32, height: f32| {
                let own = bone.pivot();
                Piece {
                    bone,
                    center: [
                        absolute[0] - own[0],
                        center_y - own[1],
                        absolute[2] - own[2],
                    ],
                    size: [size[0], height, size[2]],
                    color,
                }
            };
            match seg.split() {
                None if seg == Seg::Body => {
                    let bone = if absolute[1] < Bone::Torso.pivot()[1] {
                        Bone::Hips
                    } else {
                        Bone::Torso
                    };
                    out.push(place(bone, absolute[1], size[1]));
                }
                None => out.push(place(Bone::Head, absolute[1], size[1])),
                Some((upper, lower, joint)) => {
                    let joint_y = pivot[1] - joint;
                    let top = absolute[1] + size[1] * 0.5;
                    let bottom = absolute[1] - size[1] * 0.5;
                    if bottom >= joint_y - 1e-4 {
                        out.push(place(upper, absolute[1], size[1]));
                    } else if top <= joint_y + 1e-4 {
                        out.push(place(lower, absolute[1], size[1]));
                    } else {
                        out.push(place(upper, (top + joint_y) * 0.5, top - joint_y));
                        out.push(place(lower, (joint_y + bottom) * 0.5, joint_y - bottom));
                    }
                }
            }
        }
        out
    }

    fn limb(&mut self, bone: Seg, length: f32, width: [f32; 2], segments: &[(f32, f32, Rgb)]) {
        for &(from, to, color) in segments {
            let (from, to) = (from.clamp(0.0, 1.0), to.clamp(0.0, 1.0));
            if to <= from {
                continue;
            }
            let height = (to - from) * length;
            let center_y = -(from * length + height * 0.5);
            self.add(
                bone,
                [0.0, center_y, 0.0],
                [width[0], height, width[1]],
                color,
            );
        }
    }
}

fn scale(color: Rgb, factor: f32) -> Rgb {
    color.map(|c| (c as f32 * factor).round().clamp(0.0, 255.0) as u8)
}

fn lighten(color: Rgb, amount: f32) -> Rgb {
    color.map(|c| (c as f32 + (255.0 - c as f32) * amount).round() as u8)
}

pub fn pieces(look: &CharacterLook) -> Vec<Piece> {
    let mut b = Builder { pieces: Vec::new() };
    let skin = look.body.color;
    let hair = look.hair.color;
    let top = look.top.color;
    let bottom = look.bottom.color;
    let shoes = look.shoes.color;

    let sleeve: f32 = match look.top.style {
        0 => 0.32,
        1 => 0.0,
        _ => 0.92,
    };
    for bone in [Seg::ArmLeft, Seg::ArmRight] {
        let shoulder: f32 = if look.top.style == 1 { 0.06 } else { 0.0 };
        b.limb(
            bone,
            ARM_LENGTH,
            ARM,
            &[
                (0.0, shoulder.max(sleeve), top),
                (shoulder.max(sleeve), 1.0, skin),
            ],
        );
        b.add(bone, [0.0, -ARM_LENGTH - 0.05, 0.0], [0.1, 0.1, 0.11], skin);
    }

    let pants: f32 = match look.bottom.style {
        1 => 0.38,
        2 => 0.0,
        _ => 1.0,
    };
    let boot = match look.shoes.style {
        1 => 0.68,
        4 => 0.84,
        _ => 1.0,
    };
    for bone in [Seg::LegLeft, Seg::LegRight] {
        let pants_end = pants.min(boot);
        b.limb(
            bone,
            LEG_LENGTH,
            LEG,
            &[
                (0.0, pants_end, bottom),
                (pants_end, boot, skin),
                (boot, 1.0, scale(shoes, 0.95)),
            ],
        );
        let foot_y = -LEG_LENGTH - 0.05;
        match look.shoes.style {
            0 => {
                b.add(bone, [0.0, foot_y + 0.015, 0.05], [0.15, 0.07, 0.27], shoes);
                b.add(bone, [0.0, foot_y - 0.035, 0.05], [0.16, 0.03, 0.28], WHITE);
            }
            1 => {
                b.add(bone, [0.0, foot_y, 0.05], [0.16, 0.1, 0.28], shoes);
                b.add(
                    bone,
                    [0.0, foot_y - 0.045, 0.05],
                    [0.165, 0.02, 0.285],
                    scale(shoes, 0.55),
                );
            }
            2 => {
                b.add(bone, [0.0, foot_y + 0.01, 0.05], [0.13, 0.06, 0.25], skin);
                b.add(bone, [0.0, foot_y + 0.015, 0.09], [0.14, 0.03, 0.04], shoes);
                b.add(
                    bone,
                    [0.0, foot_y - 0.035, 0.05],
                    [0.15, 0.03, 0.27],
                    scale(shoes, 0.8),
                );
            }
            3 => {
                b.add(bone, [0.0, foot_y, 0.055], [0.13, 0.08, 0.28], shoes);
                b.add(
                    bone,
                    [0.0, foot_y + 0.035, 0.15],
                    [0.1, 0.02, 0.06],
                    lighten(shoes, 0.3),
                );
            }
            _ => {
                b.add(bone, [0.0, foot_y + 0.015, 0.05], [0.16, 0.08, 0.27], shoes);
                b.add(
                    bone,
                    [0.0, foot_y - 0.035, 0.05],
                    [0.165, 0.03, 0.28],
                    WHITE,
                );
                b.add(bone, [0.0, foot_y + 0.015, 0.18], [0.12, 0.05, 0.02], WHITE);
            }
        }
    }

    let hip_color = if look.bottom.style == 2 {
        bottom
    } else {
        scale(bottom, 0.9)
    };
    b.add(Seg::Body, [0.0, 0.98, 0.0], [0.34, 0.14, 0.2], hip_color);
    let shoulders = if look.top.style == 1 { 0.34 } else { 0.38 };
    b.add(Seg::Body, [0.0, 1.27, 0.0], [shoulders, 0.46, 0.21], top);
    b.add(Seg::Body, [0.0, 1.53, 0.0], [0.1, 0.07, 0.1], skin);
    if look.top.style == 1 {
        b.add(Seg::Body, [0.0, 1.47, 0.0], [0.4, 0.05, 0.2], skin);
        b.add(Seg::Body, [0.0, 1.27, 0.0], [0.34, 0.46, 0.21], top);
    }

    match look.top.style {
        3 => {
            b.add(
                Seg::Body,
                [0.0, 1.5, -0.12],
                [0.26, 0.12, 0.08],
                scale(top, 0.82),
            );
            b.add(
                Seg::Body,
                [0.0, 1.13, 0.11],
                [0.24, 0.1, 0.02],
                scale(top, 0.85),
            );
            b.add(Seg::Body, [0.04, 1.4, 0.11], [0.015, 0.1, 0.01], WHITE);
            b.add(Seg::Body, [-0.04, 1.4, 0.11], [0.015, 0.1, 0.01], WHITE);
        }
        4 => {
            b.add(Seg::Body, [0.0, 1.29, 0.106], [0.08, 0.42, 0.01], WHITE);
            b.add(
                Seg::Body,
                [0.0, 1.49, 0.0],
                [0.3, 0.05, 0.23],
                scale(top, 0.8),
            );
        }
        _ => {}
    }

    match look.bottom.style {
        2 => {
            b.add(Seg::Body, [0.0, 0.84, 0.0], [0.4, 0.2, 0.26], bottom);
            b.add(
                Seg::Body,
                [0.0, 0.7, 0.0],
                [0.46, 0.1, 0.3],
                scale(bottom, 0.85),
            );
        }
        3 => {
            for (bone, x) in [(Seg::LegLeft, 0.085), (Seg::LegRight, -0.085)] {
                b.add(
                    bone,
                    [x, -0.38, 0.0],
                    [0.03, 0.14, 0.12],
                    scale(bottom, 0.8),
                );
            }
        }
        4 => {
            b.add(Seg::Body, [0.0, 1.2, 0.106], [0.24, 0.24, 0.01], bottom);
            b.add(Seg::Body, [0.08, 1.42, 0.106], [0.04, 0.2, 0.01], bottom);
            b.add(Seg::Body, [-0.08, 1.42, 0.106], [0.04, 0.2, 0.01], bottom);
            b.add(
                Seg::Body,
                [0.08, 1.3, 0.112],
                [0.03, 0.03, 0.01],
                lighten(bottom, 0.5),
            );
            b.add(
                Seg::Body,
                [-0.08, 1.3, 0.112],
                [0.03, 0.03, 0.01],
                lighten(bottom, 0.5),
            );
        }
        _ => {}
    }

    b.add(Seg::Head, [0.0, 0.15, 0.0], [0.22, 0.26, 0.23], skin);
    b.add(Seg::Head, [0.055, 0.16, 0.116], [0.035, 0.035, 0.01], EYE);
    b.add(Seg::Head, [-0.055, 0.16, 0.116], [0.035, 0.035, 0.01], EYE);
    b.add(
        Seg::Head,
        [0.0, 0.1, 0.12],
        [0.03, 0.04, 0.02],
        scale(skin, 0.9),
    );

    let tip = lighten(hair, 0.15);
    match look.hair.style {
        0 => {
            b.add(Seg::Head, [0.0, 0.27, -0.005], [0.24, 0.06, 0.245], hair);
            b.add(Seg::Head, [0.0, 0.18, -0.08], [0.24, 0.16, 0.09], hair);
            b.add(Seg::Head, [0.0, 0.245, 0.105], [0.23, 0.04, 0.03], hair);
        }
        1 => {
            b.add(Seg::Head, [0.0, 0.27, -0.005], [0.24, 0.06, 0.245], hair);
            b.add(Seg::Head, [0.0, 0.18, -0.08], [0.24, 0.16, 0.09], hair);
            for (x, z) in [
                (-0.07, -0.06),
                (0.0, -0.06),
                (0.07, -0.06),
                (-0.04, 0.04),
                (0.04, 0.04),
            ] {
                b.add(Seg::Head, [x, 0.33, z], [0.05, 0.07, 0.05], tip);
            }
        }
        2 => {
            b.add(Seg::Head, [0.0, 0.27, -0.005], [0.25, 0.07, 0.25], hair);
            b.add(Seg::Head, [0.0, 0.08, -0.1], [0.26, 0.42, 0.07], hair);
            b.add(Seg::Head, [0.12, 0.1, -0.02], [0.03, 0.3, 0.16], hair);
            b.add(Seg::Head, [-0.12, 0.1, -0.02], [0.03, 0.3, 0.16], hair);
        }
        3 => {
            b.add(Seg::Head, [0.0, 0.27, -0.005], [0.24, 0.06, 0.245], hair);
            b.add(Seg::Head, [0.0, 0.18, -0.08], [0.24, 0.16, 0.09], hair);
            b.add(
                Seg::Head,
                [0.0, 0.2, -0.15],
                [0.07, 0.07, 0.06],
                scale(hair, 0.8),
            );
            b.add(Seg::Head, [0.0, 0.04, -0.17], [0.07, 0.26, 0.06], hair);
        }
        _ => {
            b.add(Seg::Head, [0.0, 0.27, -0.02], [0.32, 0.12, 0.32], hair);
            b.add(Seg::Head, [0.0, 0.14, -0.1], [0.32, 0.22, 0.14], hair);
            b.add(Seg::Head, [0.14, 0.16, 0.03], [0.05, 0.16, 0.14], hair);
            b.add(Seg::Head, [-0.14, 0.16, 0.03], [0.05, 0.16, 0.14], hair);
            b.add(Seg::Head, [0.0, 0.34, -0.02], [0.24, 0.04, 0.24], tip);
        }
    }

    b.rig()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::character::{Part, STYLE_COUNT};

    fn world_bounds(look: &CharacterLook) -> ([f32; 3], [f32; 3]) {
        let mut lo = [f32::MAX; 3];
        let mut hi = [f32::MIN; 3];
        for piece in pieces(look) {
            let pivot = piece.bone.pivot();
            for i in 0..3 {
                let c = pivot[i] + piece.center[i];
                lo[i] = lo[i].min(c - piece.size[i] * 0.5);
                hi[i] = hi[i].max(c + piece.size[i] * 0.5);
            }
        }
        (lo, hi)
    }

    #[test]
    fn bones_follow_their_parents() {
        for bone in Bone::ALL {
            assert_eq!(Bone::ALL[bone.index()], bone);
            if let Some(parent) = bone.parent() {
                assert!(parent.index() < bone.index(), "{bone:?}");
            }
            assert_eq!(bone.mirror().mirror(), bone);
        }
    }

    #[test]
    fn limbs_split_at_the_joints() {
        let look = CharacterLook::default();
        let pieces = pieces(&look);
        for bone in [Bone::LowerArmLeft, Bone::LowerLegRight] {
            assert!(pieces.iter().any(|p| p.bone == bone), "{bone:?}");
        }
        for piece in &pieces {
            if matches!(piece.bone, Bone::UpperArmLeft | Bone::UpperLegLeft) {
                let bottom = piece.center[1] - piece.size[1] * 0.5;
                let joint = if piece.bone == Bone::UpperArmLeft {
                    -ELBOW
                } else {
                    -KNEE
                };
                assert!(bottom >= joint - 1e-3, "{piece:?}");
            }
        }
    }

    #[test]
    fn every_piece_has_a_positive_size() {
        let look = CharacterLook::default();
        for piece in pieces(&look) {
            assert!(piece.size.iter().all(|s| *s > 0.0), "{piece:?}");
        }
    }

    #[test]
    fn model_stands_on_the_ground_at_full_height() {
        for seed in 0..50 {
            let look = CharacterLook::random(seed);
            let (lo, hi) = world_bounds(&look);
            assert!((lo[1] - 0.0).abs() < 0.03, "feet at {} for {look:?}", lo[1]);
            assert!(
                hi[1] <= MODEL_HEIGHT + 0.08,
                "top at {} for {look:?}",
                hi[1]
            );
            assert!(hi[1] >= MODEL_HEIGHT - 0.1, "top at {} for {look:?}", hi[1]);
        }
    }

    #[test]
    fn every_style_changes_the_model() {
        let base = CharacterLook::default();
        for part in Part::ALL {
            let models: Vec<_> = (0..STYLE_COUNT)
                .map(|s| pieces(&base.with_style(part, s)))
                .collect();
            for a in 0..models.len() {
                for c in a + 1..models.len() {
                    assert_ne!(models[a], models[c], "{part:?} styles {a} and {c}");
                }
            }
        }
    }
}
