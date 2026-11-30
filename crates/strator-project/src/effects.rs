use std::f32::consts::TAU;

use serde::{Deserialize, Serialize};

pub const SLIDE_DISTANCE: f32 = 160.0;
pub const LOOP_LENGTH: f32 = 4.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ease {
    Linear,
    #[default]
    Smooth,
    Out,
    Back,
    Bounce,
}

impl Ease {
    pub const ALL: [Ease; 5] = [
        Ease::Linear,
        Ease::Smooth,
        Ease::Out,
        Ease::Back,
        Ease::Bounce,
    ];

    pub fn apply(self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        match self {
            Ease::Linear => t,
            Ease::Smooth => t * t * (3.0 - 2.0 * t),
            Ease::Out => 1.0 - (1.0 - t).powi(3),
            Ease::Back => {
                let c = 1.70158;
                let u = t - 1.0;
                1.0 + (c + 1.0) * u.powi(3) + c * u.powi(2)
            }
            Ease::Bounce => {
                let n = 7.5625;
                let d = 2.75;
                if t < 1.0 / d {
                    n * t * t
                } else if t < 2.0 / d {
                    let u = t - 1.5 / d;
                    n * u * u + 0.75
                } else if t < 2.5 / d {
                    let u = t - 2.25 / d;
                    n * u * u + 0.9375
                } else {
                    let u = t - 2.625 / d;
                    n * u * u + 0.984375
                }
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose2 {
    pub offset: [f32; 2],
    pub scale: f32,
    pub rotation: f32,
    pub opacity: f32,
    pub reveal: f32,
    pub glow: f32,
}

impl Default for Pose2 {
    fn default() -> Self {
        Self {
            offset: [0.0, 0.0],
            scale: 1.0,
            rotation: 0.0,
            opacity: 1.0,
            reveal: 1.0,
            glow: 0.0,
        }
    }
}

impl Pose2 {
    fn combine(self, other: Pose2) -> Pose2 {
        Pose2 {
            offset: [
                self.offset[0] + other.offset[0],
                self.offset[1] + other.offset[1],
            ],
            scale: self.scale * other.scale,
            rotation: self.rotation + other.rotation,
            opacity: self.opacity * other.opacity,
            reveal: self.reveal.min(other.reveal),
            glow: self.glow.max(other.glow),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EntranceKind {
    #[default]
    None,
    Fade,
    SlideLeft,
    SlideRight,
    SlideUp,
    SlideDown,
    Pop,
    Zoom,
    Drop,
    Spin,
    Typewriter,
}

impl EntranceKind {
    pub const ALL: [EntranceKind; 11] = [
        EntranceKind::None,
        EntranceKind::Fade,
        EntranceKind::SlideLeft,
        EntranceKind::SlideRight,
        EntranceKind::SlideUp,
        EntranceKind::SlideDown,
        EntranceKind::Pop,
        EntranceKind::Zoom,
        EntranceKind::Drop,
        EntranceKind::Spin,
        EntranceKind::Typewriter,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Entrance {
    pub kind: EntranceKind,
    pub delay: f32,
    pub duration: f32,
    pub ease: Ease,
}

impl Default for Entrance {
    fn default() -> Self {
        Self {
            kind: EntranceKind::None,
            delay: 0.0,
            duration: 0.6,
            ease: Ease::Out,
        }
    }
}

impl Entrance {
    pub fn end(&self) -> f32 {
        if self.kind == EntranceKind::None {
            0.0
        } else {
            self.delay.max(0.0) + self.duration.max(0.0)
        }
    }

    pub fn pose(&self, time: f32) -> Pose2 {
        if self.kind == EntranceKind::None {
            return Pose2::default();
        }
        let raw = if self.duration <= 0.0 {
            if time >= self.delay { 1.0 } else { 0.0 }
        } else {
            ((time - self.delay) / self.duration).clamp(0.0, 1.0)
        };
        let t = self.ease.apply(raw);
        let fade = Ease::Out.apply(raw * 2.0);
        let away = 1.0 - t;
        let mut pose = Pose2::default();
        match self.kind {
            EntranceKind::None => {}
            EntranceKind::Fade => pose.opacity = t.clamp(0.0, 1.0),
            EntranceKind::SlideLeft => {
                pose.offset[0] = SLIDE_DISTANCE * away;
                pose.opacity = fade;
            }
            EntranceKind::SlideRight => {
                pose.offset[0] = -SLIDE_DISTANCE * away;
                pose.opacity = fade;
            }
            EntranceKind::SlideUp => {
                pose.offset[1] = SLIDE_DISTANCE * away;
                pose.opacity = fade;
            }
            EntranceKind::SlideDown => {
                pose.offset[1] = -SLIDE_DISTANCE * away;
                pose.opacity = fade;
            }
            EntranceKind::Pop => {
                pose.scale = t.max(0.0);
                pose.opacity = fade;
            }
            EntranceKind::Zoom => {
                pose.scale = 1.0 + 1.5 * away;
                pose.opacity = fade;
            }
            EntranceKind::Drop => {
                pose.offset[1] = -SLIDE_DISTANCE * 2.0 * away;
                pose.opacity = fade;
            }
            EntranceKind::Spin => {
                pose.rotation = -360.0 * away;
                pose.scale = t.max(0.0);
                pose.opacity = fade;
            }
            EntranceKind::Typewriter => {
                pose.reveal = raw;
                pose.opacity = if time >= self.delay { 1.0 } else { 0.0 };
            }
        }
        pose
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LoopKind {
    #[default]
    None,
    Pulse,
    Bob,
    Sway,
    Shake,
    Blink,
    Glow,
    Spin,
}

impl LoopKind {
    pub const ALL: [LoopKind; 8] = [
        LoopKind::None,
        LoopKind::Pulse,
        LoopKind::Bob,
        LoopKind::Sway,
        LoopKind::Shake,
        LoopKind::Blink,
        LoopKind::Glow,
        LoopKind::Spin,
    ];

    pub fn default_amount(self) -> f32 {
        match self {
            LoopKind::None => 0.0,
            LoopKind::Pulse => 0.06,
            LoopKind::Bob => 12.0,
            LoopKind::Sway => 6.0,
            LoopKind::Shake => 4.0,
            LoopKind::Blink => 0.3,
            LoopKind::Glow => 1.0,
            LoopKind::Spin => 1.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Loop {
    pub kind: LoopKind,
    pub period: f32,
    pub amount: f32,
}

impl Default for Loop {
    fn default() -> Self {
        Self {
            kind: LoopKind::None,
            period: 1.6,
            amount: 0.0,
        }
    }
}

impl Loop {
    pub fn pose(&self, time: f32) -> Pose2 {
        let mut pose = Pose2::default();
        if self.kind == LoopKind::None || time <= 0.0 {
            return pose;
        }
        let period = self.period.max(0.05);
        let phase = (time / period).fract();
        let wave = (phase * TAU).sin();
        let amount = self.amount;
        match self.kind {
            LoopKind::None => {}
            LoopKind::Pulse => pose.scale = 1.0 + amount * 0.5 * (1.0 - (phase * TAU).cos()),
            LoopKind::Bob => pose.offset[1] = -amount * wave,
            LoopKind::Sway => pose.rotation = amount * wave,
            LoopKind::Shake => {
                let step = (time / period * 12.0).floor();
                pose.offset[0] = amount * (step * 12.9898).sin();
                pose.offset[1] = amount * (step * 78.233).cos();
            }
            LoopKind::Blink => {
                let low = (1.0 - amount).clamp(0.0, 1.0);
                pose.opacity = low + (1.0 - low) * 0.5 * (1.0 + (phase * TAU).cos());
            }
            LoopKind::Glow => {
                pose.glow = amount.clamp(0.0, 1.0) * 0.5 * (1.0 - (phase * TAU).cos())
            }
            LoopKind::Spin => pose.rotation = 360.0 * phase * amount,
        }
        pose
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AnimKey {
    pub time: f32,
    pub offset: [f32; 2],
    pub scale: f32,
    pub rotation: f32,
    pub opacity: f32,
    pub ease: Ease,
}

impl Default for AnimKey {
    fn default() -> Self {
        Self {
            time: 0.0,
            offset: [0.0, 0.0],
            scale: 1.0,
            rotation: 0.0,
            opacity: 1.0,
            ease: Ease::Smooth,
        }
    }
}

impl AnimKey {
    fn pose(&self) -> Pose2 {
        Pose2 {
            offset: self.offset,
            scale: self.scale,
            rotation: self.rotation,
            opacity: self.opacity.clamp(0.0, 1.0),
            ..Pose2::default()
        }
    }

    fn blend(&self, next: &AnimKey, t: f32) -> Pose2 {
        let t = next.ease.apply(t);
        let mix = |a: f32, b: f32| a + (b - a) * t;
        Pose2 {
            offset: [
                mix(self.offset[0], next.offset[0]),
                mix(self.offset[1], next.offset[1]),
            ],
            scale: mix(self.scale, next.scale),
            rotation: mix(self.rotation, next.rotation),
            opacity: mix(self.opacity, next.opacity).clamp(0.0, 1.0),
            ..Pose2::default()
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Timeline {
    pub keys: Vec<AnimKey>,
    pub repeat: bool,
}

impl Timeline {
    pub fn sort(&mut self) {
        for key in &mut self.keys {
            key.time = key.time.max(0.0);
        }
        self.keys.sort_by(|a, b| a.time.total_cmp(&b.time));
    }

    pub fn end(&self) -> f32 {
        self.keys.last().map_or(0.0, |k| k.time)
    }

    pub fn pose(&self, time: f32) -> Pose2 {
        let (Some(first), Some(last)) = (self.keys.first(), self.keys.last()) else {
            return Pose2::default();
        };
        let mut time = time;
        if self.repeat && last.time > first.time && time > last.time {
            let span = last.time - first.time;
            time = first.time + (time - first.time) % span;
        }
        if time <= first.time {
            return first.pose();
        }
        for pair in self.keys.windows(2) {
            let (a, b) = (&pair[0], &pair[1]);
            if time <= b.time {
                let span = b.time - a.time;
                let t = if span <= 0.0 {
                    1.0
                } else {
                    (time - a.time) / span
                };
                return a.blend(b, t);
            }
        }
        last.pose()
    }

    pub fn insert(&mut self, time: f32) -> usize {
        let time = time.max(0.0);
        let pose = self.pose(time);
        let key = AnimKey {
            time,
            offset: pose.offset,
            scale: pose.scale,
            rotation: pose.rotation,
            opacity: pose.opacity,
            ease: Ease::Smooth,
        };
        if let Some(index) = self.keys.iter().position(|k| (k.time - time).abs() < 0.001) {
            self.keys[index] = AnimKey {
                ease: self.keys[index].ease,
                ..key
            };
            return index;
        }
        let index = self.keys.partition_point(|k| k.time < time);
        self.keys.insert(index, key);
        index
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Animation {
    pub entrance: Entrance,
    #[serde(rename = "loop")]
    pub looping: Loop,
    pub timeline: Timeline,
}

impl Animation {
    pub fn is_none(&self) -> bool {
        *self == Animation::default()
    }

    pub fn length(&self) -> f32 {
        let looping = if self.looping.kind == LoopKind::None {
            0.0
        } else {
            self.entrance.end() + LOOP_LENGTH
        };
        self.entrance.end().max(self.timeline.end()).max(looping)
    }

    pub fn pose(&self, time: f32) -> Pose2 {
        let start = self.entrance.end();
        self.entrance
            .pose(time)
            .combine(self.timeline.pose(time))
            .combine(self.looping.pose(time - start))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Shadow {
    pub enabled: bool,
    pub offset: [f32; 2],
    pub softness: f32,
    pub color: [u8; 3],
    pub opacity: f32,
}

impl Default for Shadow {
    fn default() -> Self {
        Self {
            enabled: false,
            offset: [0.0, 6.0],
            softness: 8.0,
            color: [0, 0, 0],
            opacity: 0.5,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TextLook {
    pub depth: f32,
    pub depth_angle: f32,
    pub depth_color: [u8; 3],
    pub highlight: bool,
    pub outline: f32,
    pub outline_color: [u8; 3],
    pub glow: f32,
    pub glow_color: [u8; 3],
    pub shadow: Shadow,
}

impl Default for TextLook {
    fn default() -> Self {
        Self {
            depth: 0.0,
            depth_angle: 135.0,
            depth_color: [60, 70, 110],
            highlight: false,
            outline: 0.0,
            outline_color: [0, 0, 0],
            glow: 0.0,
            glow_color: [255, 220, 120],
            shadow: Shadow::default(),
        }
    }
}

impl TextLook {
    pub fn is_plain(&self) -> bool {
        *self == TextLook::default()
    }

    pub fn depth_step(&self) -> [f32; 2] {
        let angle = self.depth_angle.to_radians();
        [angle.cos(), angle.sin()]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ButtonShape {
    Flat,
    #[default]
    Rounded,
    Pill,
    Outline,
    Beveled,
}

impl ButtonShape {
    pub const ALL: [ButtonShape; 5] = [
        ButtonShape::Flat,
        ButtonShape::Rounded,
        ButtonShape::Pill,
        ButtonShape::Outline,
        ButtonShape::Beveled,
    ];

    pub fn radius(self, radius: f32, height: f32) -> f32 {
        match self {
            ButtonShape::Flat => 0.0,
            ButtonShape::Pill => height * 0.5,
            _ => radius.min(height * 0.5),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HoverEffect {
    None,
    #[default]
    Grow,
    Lift,
    Glow,
}

impl HoverEffect {
    pub const ALL: [HoverEffect; 4] = [
        HoverEffect::None,
        HoverEffect::Grow,
        HoverEffect::Lift,
        HoverEffect::Glow,
    ];
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ButtonLook {
    pub shape: ButtonShape,
    pub radius: f32,
    pub border: f32,
    pub border_color: [u8; 3],
    pub gradient: Option<[u8; 3]>,
    pub bevel: f32,
    pub shadow: Shadow,
    pub hover: HoverEffect,
    pub hover_fill: Option<[u8; 3]>,
    pub hover_text: Option<[u8; 3]>,
    pub press_fill: Option<[u8; 3]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    pub slice: f32,
    #[serde(skip_serializing_if = "TextLook::is_plain")]
    pub text: TextLook,
}

impl Default for ButtonLook {
    fn default() -> Self {
        Self {
            shape: ButtonShape::Rounded,
            radius: 10.0,
            border: 0.0,
            border_color: [255, 255, 255],
            gradient: None,
            bevel: 8.0,
            shadow: Shadow::default(),
            hover: HoverEffect::Grow,
            hover_fill: None,
            hover_text: None,
            press_fill: None,
            image: None,
            slice: 16.0,
            text: TextLook::default(),
        }
    }
}

impl ButtonLook {
    pub fn is_plain(&self) -> bool {
        *self == ButtonLook::default()
    }
}

pub fn lighter(color: [u8; 3], amount: f32) -> [u8; 3] {
    color.map(|c| (c as f32 + (255.0 - c as f32) * amount.clamp(0.0, 1.0)).round() as u8)
}

pub fn darker(color: [u8; 3], amount: f32) -> [u8; 3] {
    color.map(|c| (c as f32 * (1.0 - amount.clamp(0.0, 1.0))).round() as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 0.001
    }

    #[test]
    fn eases_start_and_end_in_place() {
        for ease in Ease::ALL {
            assert!(close(ease.apply(0.0), 0.0), "{ease:?}");
            assert!(close(ease.apply(1.0), 1.0), "{ease:?}");
        }
        assert!(Ease::Back.apply(0.8) > 1.0);
    }

    #[test]
    fn entrance_ends_at_rest() {
        for kind in EntranceKind::ALL {
            let entrance = Entrance {
                kind,
                delay: 0.5,
                ..Entrance::default()
            };
            let pose = entrance.pose(entrance.end() + 0.01);
            assert_eq!(pose.offset, [0.0, 0.0], "{kind:?}");
            assert!(close(pose.scale, 1.0), "{kind:?}");
            assert!(close(pose.opacity, 1.0), "{kind:?}");
            assert!(close(pose.reveal, 1.0), "{kind:?}");
            assert!(close(pose.rotation.rem_euclid(360.0), 0.0), "{kind:?}");
        }
    }

    #[test]
    fn entrance_waits_for_its_delay() {
        let entrance = Entrance {
            kind: EntranceKind::Fade,
            delay: 1.0,
            ..Entrance::default()
        };
        assert_eq!(entrance.pose(0.5).opacity, 0.0);
        let slide = Entrance {
            kind: EntranceKind::SlideLeft,
            ..Entrance::default()
        };
        assert!(close(slide.pose(0.0).offset[0], SLIDE_DISTANCE));
    }

    #[test]
    fn loop_starts_after_the_entrance() {
        let animation = Animation {
            entrance: Entrance {
                kind: EntranceKind::Fade,
                delay: 0.0,
                duration: 1.0,
                ease: Ease::Linear,
            },
            looping: Loop {
                kind: LoopKind::Bob,
                period: 1.0,
                amount: 10.0,
            },
            ..Animation::default()
        };
        assert_eq!(animation.pose(0.5).offset[1], 0.0);
        assert!(close(animation.pose(1.25).offset[1], -10.0));
        assert!(close(animation.length(), 1.0 + LOOP_LENGTH));
    }

    #[test]
    fn timeline_blends_between_keys() {
        let mut timeline = Timeline {
            keys: vec![
                AnimKey {
                    time: 1.0,
                    offset: [100.0, 0.0],
                    ease: Ease::Linear,
                    ..AnimKey::default()
                },
                AnimKey {
                    time: 0.0,
                    ease: Ease::Linear,
                    ..AnimKey::default()
                },
            ],
            repeat: false,
        };
        timeline.sort();
        assert!(close(timeline.pose(0.5).offset[0], 50.0));
        assert!(close(timeline.pose(3.0).offset[0], 100.0));
        timeline.repeat = true;
        assert!(close(timeline.pose(1.5).offset[0], 50.0));
        assert_eq!(timeline.end(), 1.0);
    }

    #[test]
    fn inserts_a_key_from_the_current_pose() {
        let mut timeline = Timeline::default();
        assert_eq!(timeline.insert(0.0), 0);
        timeline.keys[0].scale = 2.0;
        assert_eq!(timeline.insert(2.0), 1);
        assert!(close(timeline.keys[1].scale, 2.0));
        assert_eq!(timeline.insert(1.0), 1);
        assert_eq!(timeline.insert(1.0), 1);
        assert_eq!(timeline.keys.len(), 3);
    }

    #[test]
    fn loops_move_and_return() {
        let bob = Loop {
            kind: LoopKind::Bob,
            period: 2.0,
            amount: 8.0,
        };
        assert!(close(bob.pose(2.0).offset[1], 0.0));
        let blink = Loop {
            kind: LoopKind::Blink,
            period: 1.0,
            amount: 0.4,
        };
        assert!(close(blink.pose(0.5).opacity, 0.6));
        let glow = Loop {
            kind: LoopKind::Glow,
            period: 1.0,
            amount: 1.0,
        };
        assert!(close(glow.pose(0.5).glow, 1.0));
    }

    #[test]
    fn plain_looks_are_left_out_of_files() {
        let look: ButtonLook = serde_json::from_str("{}").unwrap();
        assert!(look.is_plain());
        let text = TextLook {
            depth: 6.0,
            ..TextLook::default()
        };
        assert!(!text.is_plain());
        let animation: Animation = serde_json::from_str(r#"{"loop": {"kind": "pulse"}}"#).unwrap();
        assert_eq!(animation.looping.kind, LoopKind::Pulse);
    }

    #[test]
    fn shapes_limit_the_radius() {
        assert_eq!(ButtonShape::Flat.radius(10.0, 40.0), 0.0);
        assert_eq!(ButtonShape::Pill.radius(10.0, 40.0), 20.0);
        assert_eq!(ButtonShape::Rounded.radius(50.0, 40.0), 20.0);
        assert_eq!(lighter([0, 100, 255], 0.5), [128, 178, 255]);
        assert_eq!(darker([200, 100, 0], 0.5), [100, 50, 0]);
    }
}
