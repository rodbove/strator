use crate::character::CharacterLook;

pub const MODEL_HEIGHT: f32 = 1.86;

type Rgb = [u8; 3];

const EYE: Rgb = [30, 24, 34];
const WHITE: Rgb = [238, 238, 238];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Bone {
    Body,
    Head,
    ArmLeft,
    ArmRight,
    LegLeft,
    LegRight,
}

impl Bone {
    pub const ALL: [Bone; 6] = [
        Bone::Body,
        Bone::Head,
        Bone::ArmLeft,
        Bone::ArmRight,
        Bone::LegLeft,
        Bone::LegRight,
    ];

    pub fn pivot(self) -> [f32; 3] {
        match self {
            Bone::Body => [0.0, 0.0, 0.0],
            Bone::Head => [0.0, 1.56, 0.0],
            Bone::ArmLeft => [0.235, 1.47, 0.0],
            Bone::ArmRight => [-0.235, 1.47, 0.0],
            Bone::LegLeft => [0.095, 0.94, 0.0],
            Bone::LegRight => [-0.095, 0.94, 0.0],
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
    pieces: Vec<Piece>,
}

impl Builder {
    fn add(&mut self, bone: Bone, center: [f32; 3], size: [f32; 3], color: Rgb) {
        self.pieces.push(Piece {
            bone,
            center,
            size,
            color,
        });
    }

    fn limb(&mut self, bone: Bone, length: f32, width: [f32; 2], segments: &[(f32, f32, Rgb)]) {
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
    for bone in [Bone::ArmLeft, Bone::ArmRight] {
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
    for bone in [Bone::LegLeft, Bone::LegRight] {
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
    b.add(Bone::Body, [0.0, 0.98, 0.0], [0.34, 0.14, 0.2], hip_color);
    let shoulders = if look.top.style == 1 { 0.34 } else { 0.38 };
    b.add(Bone::Body, [0.0, 1.27, 0.0], [shoulders, 0.46, 0.21], top);
    b.add(Bone::Body, [0.0, 1.53, 0.0], [0.1, 0.07, 0.1], skin);
    if look.top.style == 1 {
        b.add(Bone::Body, [0.0, 1.47, 0.0], [0.4, 0.05, 0.2], skin);
        b.add(Bone::Body, [0.0, 1.27, 0.0], [0.34, 0.46, 0.21], top);
    }

    match look.top.style {
        3 => {
            b.add(
                Bone::Body,
                [0.0, 1.5, -0.12],
                [0.26, 0.12, 0.08],
                scale(top, 0.82),
            );
            b.add(
                Bone::Body,
                [0.0, 1.13, 0.11],
                [0.24, 0.1, 0.02],
                scale(top, 0.85),
            );
            b.add(Bone::Body, [0.04, 1.4, 0.11], [0.015, 0.1, 0.01], WHITE);
            b.add(Bone::Body, [-0.04, 1.4, 0.11], [0.015, 0.1, 0.01], WHITE);
        }
        4 => {
            b.add(Bone::Body, [0.0, 1.29, 0.106], [0.08, 0.42, 0.01], WHITE);
            b.add(
                Bone::Body,
                [0.0, 1.49, 0.0],
                [0.3, 0.05, 0.23],
                scale(top, 0.8),
            );
        }
        _ => {}
    }

    match look.bottom.style {
        2 => {
            b.add(Bone::Body, [0.0, 0.84, 0.0], [0.4, 0.2, 0.26], bottom);
            b.add(
                Bone::Body,
                [0.0, 0.7, 0.0],
                [0.46, 0.1, 0.3],
                scale(bottom, 0.85),
            );
        }
        3 => {
            for (bone, x) in [(Bone::LegLeft, 0.085), (Bone::LegRight, -0.085)] {
                b.add(
                    bone,
                    [x, -0.38, 0.0],
                    [0.03, 0.14, 0.12],
                    scale(bottom, 0.8),
                );
            }
        }
        4 => {
            b.add(Bone::Body, [0.0, 1.2, 0.106], [0.24, 0.24, 0.01], bottom);
            b.add(Bone::Body, [0.08, 1.42, 0.106], [0.04, 0.2, 0.01], bottom);
            b.add(Bone::Body, [-0.08, 1.42, 0.106], [0.04, 0.2, 0.01], bottom);
            b.add(
                Bone::Body,
                [0.08, 1.3, 0.112],
                [0.03, 0.03, 0.01],
                lighten(bottom, 0.5),
            );
            b.add(
                Bone::Body,
                [-0.08, 1.3, 0.112],
                [0.03, 0.03, 0.01],
                lighten(bottom, 0.5),
            );
        }
        _ => {}
    }

    b.add(Bone::Head, [0.0, 0.15, 0.0], [0.22, 0.26, 0.23], skin);
    b.add(Bone::Head, [0.055, 0.16, 0.116], [0.035, 0.035, 0.01], EYE);
    b.add(Bone::Head, [-0.055, 0.16, 0.116], [0.035, 0.035, 0.01], EYE);
    b.add(
        Bone::Head,
        [0.0, 0.1, 0.12],
        [0.03, 0.04, 0.02],
        scale(skin, 0.9),
    );

    let tip = lighten(hair, 0.15);
    match look.hair.style {
        0 => {
            b.add(Bone::Head, [0.0, 0.27, -0.005], [0.24, 0.06, 0.245], hair);
            b.add(Bone::Head, [0.0, 0.18, -0.08], [0.24, 0.16, 0.09], hair);
            b.add(Bone::Head, [0.0, 0.245, 0.105], [0.23, 0.04, 0.03], hair);
        }
        1 => {
            b.add(Bone::Head, [0.0, 0.27, -0.005], [0.24, 0.06, 0.245], hair);
            b.add(Bone::Head, [0.0, 0.18, -0.08], [0.24, 0.16, 0.09], hair);
            for (x, z) in [
                (-0.07, -0.06),
                (0.0, -0.06),
                (0.07, -0.06),
                (-0.04, 0.04),
                (0.04, 0.04),
            ] {
                b.add(Bone::Head, [x, 0.33, z], [0.05, 0.07, 0.05], tip);
            }
        }
        2 => {
            b.add(Bone::Head, [0.0, 0.27, -0.005], [0.25, 0.07, 0.25], hair);
            b.add(Bone::Head, [0.0, 0.08, -0.1], [0.26, 0.42, 0.07], hair);
            b.add(Bone::Head, [0.12, 0.1, -0.02], [0.03, 0.3, 0.16], hair);
            b.add(Bone::Head, [-0.12, 0.1, -0.02], [0.03, 0.3, 0.16], hair);
        }
        3 => {
            b.add(Bone::Head, [0.0, 0.27, -0.005], [0.24, 0.06, 0.245], hair);
            b.add(Bone::Head, [0.0, 0.18, -0.08], [0.24, 0.16, 0.09], hair);
            b.add(
                Bone::Head,
                [0.0, 0.2, -0.15],
                [0.07, 0.07, 0.06],
                scale(hair, 0.8),
            );
            b.add(Bone::Head, [0.0, 0.04, -0.17], [0.07, 0.26, 0.06], hair);
        }
        _ => {
            b.add(Bone::Head, [0.0, 0.27, -0.02], [0.32, 0.12, 0.32], hair);
            b.add(Bone::Head, [0.0, 0.14, -0.1], [0.32, 0.22, 0.14], hair);
            b.add(Bone::Head, [0.14, 0.16, 0.03], [0.05, 0.16, 0.14], hair);
            b.add(Bone::Head, [-0.14, 0.16, 0.03], [0.05, 0.16, 0.14], hair);
            b.add(Bone::Head, [0.0, 0.34, -0.02], [0.24, 0.04, 0.24], tip);
        }
    }

    b.pieces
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
