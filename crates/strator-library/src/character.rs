use serde::{Deserialize, Serialize};

pub const FRAME_WIDTH: u32 = 16;
pub const FRAME_HEIGHT: u32 = 24;
pub const FRAME_COUNT: u32 = 8;
pub const SHEET_WIDTH: u32 = FRAME_WIDTH * FRAME_COUNT;
pub const BODY_HEIGHT: u32 = 21;
pub const STYLE_COUNT: u8 = 5;

type Rgb = [u8; 3];

const OUTLINE: Rgb = [24, 20, 28];
const EYE: Rgb = [30, 24, 34];
const WHITE: Rgb = [238, 238, 238];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Animation {
    Idle,
    Walk,
    Jump,
    Fall,
}

impl Animation {
    pub fn frames(self) -> &'static [u32] {
        match self {
            Animation::Idle => &[0, 1],
            Animation::Walk => &[2, 3, 4, 5],
            Animation::Jump => &[6],
            Animation::Fall => &[7],
        }
    }

    pub fn fps(self) -> f32 {
        match self {
            Animation::Idle => 2.0,
            Animation::Walk => 10.0,
            Animation::Jump | Animation::Fall => 1.0,
        }
    }

    pub fn frame_at(self, seconds: f32) -> u32 {
        let frames = self.frames();
        let step = (seconds.max(0.0) * self.fps()) as usize;
        frames[step % frames.len()]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Slot {
    pub style: u8,
    pub color: Rgb,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct CharacterLook {
    pub body: Slot,
    pub hair: Slot,
    pub top: Slot,
    pub bottom: Slot,
    pub shoes: Slot,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Part {
    Body,
    Hair,
    Top,
    Bottom,
    Shoes,
}

impl Part {
    pub const ALL: [Part; 5] = [Part::Body, Part::Hair, Part::Top, Part::Bottom, Part::Shoes];

    pub fn label(self) -> &'static str {
        match self {
            Part::Body => "Body",
            Part::Hair => "Hair",
            Part::Top => "Top",
            Part::Bottom => "Bottom",
            Part::Shoes => "Shoes",
        }
    }

    pub fn styles(self) -> [&'static str; STYLE_COUNT as usize] {
        match self {
            Part::Body => ["Light", "Fair", "Tan", "Brown", "Dark"],
            Part::Hair => ["Short", "Spiky", "Long", "Ponytail", "Curly"],
            Part::Top => ["T-shirt", "Tank top", "Long sleeve", "Hoodie", "Jacket"],
            Part::Bottom => ["Jeans", "Shorts", "Skirt", "Cargo pants", "Overalls"],
            Part::Shoes => ["Sneakers", "Boots", "Sandals", "Dress shoes", "High-tops"],
        }
    }

    pub fn style_name(self, style: u8) -> &'static str {
        self.styles()[(style % STYLE_COUNT) as usize]
    }

    pub fn default_color(self, style: u8) -> Rgb {
        let colors: [Rgb; 5] = match self {
            Part::Body => [
                [255, 222, 190],
                [241, 194, 150],
                [212, 156, 110],
                [158, 104, 68],
                [96, 60, 40],
            ],
            Part::Hair => [
                [72, 46, 30],
                [34, 32, 40],
                [214, 168, 72],
                [156, 62, 32],
                [44, 30, 24],
            ],
            Part::Top => [
                [62, 112, 204],
                [222, 222, 214],
                [182, 52, 64],
                [96, 98, 110],
                [58, 80, 56],
            ],
            Part::Bottom => [
                [52, 72, 124],
                [128, 106, 74],
                [164, 44, 96],
                [98, 104, 64],
                [64, 96, 156],
            ],
            Part::Shoes => [
                [236, 236, 236],
                [96, 62, 40],
                [152, 112, 72],
                [34, 32, 36],
                [204, 54, 54],
            ],
        };
        colors[(style % STYLE_COUNT) as usize]
    }

    pub fn palette(self) -> &'static [Rgb] {
        match self {
            Part::Body => &[
                [255, 222, 190],
                [241, 194, 150],
                [212, 156, 110],
                [158, 104, 68],
                [96, 60, 40],
            ],
            Part::Hair => &[
                [72, 46, 30],
                [34, 32, 40],
                [214, 168, 72],
                [156, 62, 32],
                [44, 30, 24],
                [190, 190, 196],
                [92, 140, 210],
                [210, 92, 160],
            ],
            _ => &[
                [62, 112, 204],
                [222, 222, 214],
                [182, 52, 64],
                [96, 98, 110],
                [58, 80, 56],
                [230, 170, 50],
                [52, 72, 124],
                [128, 106, 74],
                [164, 44, 96],
                [34, 32, 36],
            ],
        }
    }
}

impl Default for CharacterLook {
    fn default() -> Self {
        let slot = |part: Part, style| Slot {
            style,
            color: part.default_color(style),
        };
        Self {
            body: slot(Part::Body, 1),
            hair: slot(Part::Hair, 0),
            top: slot(Part::Top, 0),
            bottom: slot(Part::Bottom, 0),
            shoes: slot(Part::Shoes, 0),
        }
    }
}

impl CharacterLook {
    pub fn slot(&self, part: Part) -> Slot {
        match part {
            Part::Body => self.body,
            Part::Hair => self.hair,
            Part::Top => self.top,
            Part::Bottom => self.bottom,
            Part::Shoes => self.shoes,
        }
    }

    pub fn slot_mut(&mut self, part: Part) -> &mut Slot {
        match part {
            Part::Body => &mut self.body,
            Part::Hair => &mut self.hair,
            Part::Top => &mut self.top,
            Part::Bottom => &mut self.bottom,
            Part::Shoes => &mut self.shoes,
        }
    }

    pub fn with_style(mut self, part: Part, style: u8) -> Self {
        let style = style % STYLE_COUNT;
        *self.slot_mut(part) = Slot {
            style,
            color: part.default_color(style),
        };
        self
    }

    pub fn random(seed: u64) -> Self {
        let mut state = seed ^ 0x9E37_79B9_7F4A_7C15;
        let mut next = move || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        let mut look = Self::default();
        for part in Part::ALL {
            let style = (next() % STYLE_COUNT as u64) as u8;
            let palette = part.palette();
            let color = if part == Part::Body {
                palette[style as usize]
            } else {
                palette[(next() % palette.len() as u64) as usize]
            };
            *look.slot_mut(part) = Slot { style, color };
        }
        look
    }

    pub fn sheet(&self) -> Vec<u8> {
        let mut rgba = vec![0u8; (SHEET_WIDTH * FRAME_HEIGHT * 4) as usize];
        for (index, pose) in POSES.iter().enumerate() {
            let frame = draw(self, pose);
            for y in 0..FRAME_HEIGHT as usize {
                for x in 0..FRAME_WIDTH as usize {
                    if let Some([r, g, b]) = frame.px[y][x] {
                        let sx = index * FRAME_WIDTH as usize + x;
                        let i = (y * SHEET_WIDTH as usize + sx) * 4;
                        rgba[i..i + 4].copy_from_slice(&[r, g, b, 255]);
                    }
                }
            }
        }
        rgba
    }
}

#[derive(Debug, Clone, Copy)]
struct Pose {
    head_dy: i32,
    lift: i32,
    back_hand: (i32, i32),
    front_hand: (i32, i32),
    back_ankle: (i32, i32),
    front_ankle: (i32, i32),
}

const fn pose(
    head_dy: i32,
    lift: i32,
    back_hand: (i32, i32),
    front_hand: (i32, i32),
    back_ankle: (i32, i32),
    front_ankle: (i32, i32),
) -> Pose {
    Pose {
        head_dy,
        lift,
        back_hand,
        front_hand,
        back_ankle,
        front_ankle,
    }
}

const POSES: [Pose; FRAME_COUNT as usize] = [
    pose(0, 0, (6, 14), (7, 14), (6, 20), (8, 20)),
    pose(1, 0, (6, 14), (7, 14), (6, 20), (8, 20)),
    pose(0, 0, (9, 14), (5, 14), (4, 20), (10, 20)),
    pose(0, 1, (7, 14), (7, 14), (7, 19), (7, 20)),
    pose(0, 0, (5, 14), (9, 14), (10, 20), (4, 20)),
    pose(0, 1, (7, 14), (7, 14), (7, 20), (7, 19)),
    pose(0, 0, (4, 8), (10, 8), (5, 18), (10, 18)),
    pose(0, 0, (3, 10), (11, 10), (5, 20), (9, 19)),
];

const HAIR: [[&str; 12]; STYLE_COUNT as usize] = [
    [
        "...........",
        "...#####...",
        "..#######..",
        "..#######..",
        "..####.....",
        "..###......",
        "..##.......",
        "...........",
        "...........",
        "...........",
        "...........",
        "...........",
    ],
    [
        "...#.#.#...",
        "..#######..",
        "..########.",
        "..#######..",
        "..####.....",
        "..###......",
        "..##.......",
        "...........",
        "...........",
        "...........",
        "...........",
        "...........",
    ],
    [
        "...........",
        "...#####...",
        "..#######..",
        ".########..",
        ".#####.....",
        ".####......",
        ".####......",
        ".####......",
        ".####......",
        ".###.......",
        "..##.......",
        "...........",
    ],
    [
        "...........",
        "...#####...",
        "..#######..",
        ".########..",
        "######.....",
        "##.###.....",
        "##..##.....",
        "##.........",
        "#..........",
        "...........",
        "...........",
        "...........",
    ],
    [
        "..#######..",
        ".#########.",
        "###########",
        "#########..",
        "######.....",
        "#####......",
        "####.......",
        ".##........",
        "...........",
        "...........",
        "...........",
        "...........",
    ],
];

struct Frame {
    px: [[Option<Rgb>; FRAME_WIDTH as usize]; FRAME_HEIGHT as usize],
}

impl Frame {
    fn new() -> Self {
        Self {
            px: [[None; FRAME_WIDTH as usize]; FRAME_HEIGHT as usize],
        }
    }

    fn set(&mut self, x: i32, y: i32, color: Rgb) {
        if (0..FRAME_WIDTH as i32).contains(&x) && (0..FRAME_HEIGHT as i32).contains(&y) {
            self.px[y as usize][x as usize] = Some(color);
        }
    }

    fn get(&self, x: i32, y: i32) -> Option<Rgb> {
        if (0..FRAME_WIDTH as i32).contains(&x) && (0..FRAME_HEIGHT as i32).contains(&y) {
            self.px[y as usize][x as usize]
        } else {
            None
        }
    }

    fn stamp(&mut self, x: i32, y: i32, color: Rgb) {
        for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            self.set(x + dx, y + dy, color);
        }
    }

    fn limb(&mut self, from: (i32, i32), to: (i32, i32), mut color: impl FnMut(f32) -> Rgb) {
        let points = line(from, to);
        let last = (points.len() - 1).max(1) as f32;
        for (i, (x, y)) in points.into_iter().enumerate() {
            self.stamp(x, y, color(i as f32 / last));
        }
    }

    fn arm(&mut self, from: (i32, i32), to: (i32, i32), color: impl Fn(f32) -> Rgb) {
        let points = line(from, to);
        let last = (points.len() - 1).max(1) as f32;
        for (i, (x, y)) in points.iter().copied().enumerate() {
            self.stamp(x, y, color(i as f32 / last));
        }
        for (i, (x, y)) in points.into_iter().enumerate() {
            let c = color(i as f32 / last);
            self.set(x, y, scale(c, 0.8));
            self.set(x, y + 1, scale(c, 0.8));
        }
    }

    fn outline(&mut self) {
        let mut edges = Vec::new();
        for y in 0..FRAME_HEIGHT as i32 {
            for x in 0..FRAME_WIDTH as i32 {
                if self.get(x, y).is_none()
                    && [(1, 0), (-1, 0), (0, 1), (0, -1)]
                        .iter()
                        .any(|(dx, dy)| self.get(x + dx, y + dy).is_some())
                {
                    edges.push((x, y));
                }
            }
        }
        for (x, y) in edges {
            self.set(x, y, OUTLINE);
        }
    }
}

fn line(from: (i32, i32), to: (i32, i32)) -> Vec<(i32, i32)> {
    let (mut x, mut y) = from;
    let dx = (to.0 - x).abs();
    let dy = -(to.1 - y).abs();
    let sx = if x < to.0 { 1 } else { -1 };
    let sy = if y < to.1 { 1 } else { -1 };
    let mut err = dx + dy;
    let mut points = vec![(x, y)];
    while (x, y) != to {
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x += sx;
        }
        if e2 <= dx {
            err += dx;
            y += sy;
        }
        points.push((x, y));
    }
    points
}

fn scale(color: Rgb, factor: f32) -> Rgb {
    color.map(|c| (c as f32 * factor).round().clamp(0.0, 255.0) as u8)
}

fn lighten(color: Rgb, amount: f32) -> Rgb {
    color.map(|c| (c as f32 + (255.0 - c as f32) * amount).round() as u8)
}

const BACK: f32 = 0.72;

fn draw(look: &CharacterLook, pose: &Pose) -> Frame {
    let mut frame = Frame::new();
    let skin = look.body.color;
    let top = look.top.color;
    let bottom = look.bottom.color;
    let shoes = look.shoes.color;
    let lift = pose.lift;
    let shoulder = (7, 10 - lift);
    let back_shoulder = (6, 10 - lift);
    let lifted = |(x, y): (i32, i32)| (x, y - lift);

    let sleeve = match look.top.style {
        0 => 0.35,
        1 => -1.0,
        _ => 0.8,
    };
    let arm = |t: f32| if t <= sleeve { top } else { skin };
    let leg_length = match look.bottom.style {
        1 => 0.4,
        2 => -1.0,
        _ => 1.0,
    };
    let boot_from = match look.shoes.style {
        1 => 0.6,
        4 => 0.8,
        _ => 2.0,
    };
    let leg = |t: f32, front: bool| {
        if t >= boot_from {
            shoes
        } else if t <= leg_length {
            if look.bottom.style == 3 && front && (0.35..=0.6).contains(&t) {
                scale(bottom, 0.78)
            } else {
                bottom
            }
        } else {
            skin
        }
    };

    frame.arm(back_shoulder, lifted(pose.back_hand), |t| {
        scale(arm(t), BACK)
    });
    frame.limb((6, 15 - lift), pose.back_ankle, |t| {
        scale(leg(t, false), BACK)
    });
    foot(&mut frame, look, pose.back_ankle, BACK);

    for row in 0..6 {
        for col in 0..5 {
            let mut color = torso(look, row, col);
            if col == 0 {
                color = scale(color, 0.86);
            }
            frame.set(6 + col, 10 - lift + row, color);
        }
    }
    if look.top.style == 3 {
        for (x, y) in [(4, 8), (4, 9), (4, 10), (5, 10)] {
            frame.set(x, y - lift, scale(top, 0.82));
        }
    }

    frame.limb((8, 15 - lift), pose.front_ankle, |t| leg(t, true));
    foot(&mut frame, look, pose.front_ankle, 1.0);

    if look.bottom.style == 2 {
        for (r, (x0, x1)) in [(6, 11), (5, 11), (5, 12), (4, 12)].into_iter().enumerate() {
            let color = if r == 3 { scale(bottom, 0.8) } else { bottom };
            for x in x0..x1 {
                frame.set(x, 15 - lift + r as i32, color);
            }
        }
    }

    let head_y = 3 + pose.head_dy - lift;
    for y in head_y..head_y + 7 {
        for x in 5..12 {
            frame.set(x, y, skin);
        }
    }
    frame.set(7, head_y + 3, scale(skin, 0.85));
    frame.set(7, head_y + 4, scale(skin, 0.85));
    frame.set(10, head_y + 3, EYE);
    frame.set(10, head_y + 4, EYE);

    let mask = &HAIR[(look.hair.style % STYLE_COUNT) as usize];
    let filled = |r: i32, c: i32| {
        r >= 0
            && c >= 0
            && mask
                .get(r as usize)
                .and_then(|row| row.as_bytes().get(c as usize))
                .is_some_and(|b| *b == b'#')
    };
    for r in 0..mask.len() as i32 {
        for c in 0..11 {
            if filled(r, c) {
                let color = if filled(r - 1, c) {
                    look.hair.color
                } else {
                    lighten(look.hair.color, 0.25)
                };
                frame.set(3 + c, head_y - 2 + r, color);
            }
        }
    }

    frame.arm(shoulder, lifted(pose.front_hand), arm);
    frame.outline();
    frame
}

fn torso(look: &CharacterLook, row: i32, col: i32) -> Rgb {
    let top = look.top.color;
    let bottom = look.bottom.color;
    if row == 5 {
        return if look.bottom.style == 2 {
            bottom
        } else {
            scale(bottom, 0.85)
        };
    }
    if look.bottom.style == 4 {
        if (2..=4).contains(&row) && (1..=3).contains(&col) {
            return if row == 2 && (col == 1 || col == 3) {
                lighten(bottom, 0.5)
            } else {
                bottom
            };
        }
        if row < 2 && (col == 1 || col == 3) {
            return bottom;
        }
    }
    match look.top.style {
        3 if row == 4 && col >= 1 => scale(top, 0.8),
        3 if col == 4 && (1..=2).contains(&row) => WHITE,
        4 if col == 4 && row <= 4 => WHITE,
        4 if col == 3 && row == 0 => scale(top, 0.75),
        _ => top,
    }
}

fn foot(frame: &mut Frame, look: &CharacterLook, ankle: (i32, i32), shade: f32) {
    let skin = look.body.color;
    let shoes = look.shoes.color;
    let (x, y) = (ankle.0, ankle.1 + 2);
    let (upper, sole): ([Rgb; 3], Rgb) = match look.shoes.style {
        0 => ([shoes; 3], WHITE),
        1 => ([shoes; 3], scale(shoes, 0.6)),
        2 => ([skin, shoes, skin], scale(shoes, 0.8)),
        3 => ([shoes, shoes, lighten(shoes, 0.35)], scale(shoes, 0.7)),
        _ => ([shoes, shoes, WHITE], WHITE),
    };
    for (i, color) in upper.into_iter().enumerate() {
        frame.set(x + i as i32, y, scale(color, shade));
        frame.set(x + i as i32, y + 1, scale(sole, shade));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pixel(sheet: &[u8], frame: u32, x: u32, y: u32) -> [u8; 4] {
        let i = ((y * SHEET_WIDTH + frame * FRAME_WIDTH + x) * 4) as usize;
        sheet[i..i + 4].try_into().unwrap()
    }

    fn all_looks() -> impl Iterator<Item = CharacterLook> {
        (0..STYLE_COUNT).flat_map(|h| {
            (0..STYLE_COUNT).flat_map(move |t| {
                (0..STYLE_COUNT).flat_map(move |b| {
                    (0..STYLE_COUNT).map(move |s| {
                        CharacterLook::default()
                            .with_style(Part::Hair, h)
                            .with_style(Part::Top, t)
                            .with_style(Part::Bottom, b)
                            .with_style(Part::Shoes, s)
                    })
                })
            })
        })
    }

    #[test]
    fn sheet_has_the_expected_size() {
        let sheet = CharacterLook::default().sheet();
        assert_eq!(sheet.len(), (SHEET_WIDTH * FRAME_HEIGHT * 4) as usize);
    }

    #[test]
    fn eye_stays_visible_in_every_combination() {
        for look in all_looks() {
            let sheet = look.sheet();
            for (frame, pose) in POSES.iter().enumerate() {
                let y = (3 + pose.head_dy - pose.lift + 3) as u32;
                let [r, g, b, _] = pixel(&sheet, frame as u32, 10, y);
                assert_eq!([r, g, b], EYE, "{look:?} frame {frame}");
            }
        }
    }

    #[test]
    fn every_style_changes_the_sheet() {
        let base = CharacterLook::default();
        for part in Part::ALL {
            let sheets: Vec<_> = (0..STYLE_COUNT)
                .map(|s| base.with_style(part, s).sheet())
                .collect();
            for a in 0..sheets.len() {
                for b in a + 1..sheets.len() {
                    assert_ne!(sheets[a], sheets[b], "{part:?} styles {a} and {b}");
                }
            }
        }
    }

    #[test]
    fn feet_touch_the_bottom_row_when_idle() {
        let sheet = CharacterLook::default().sheet();
        let solid = (0..FRAME_WIDTH).any(|x| pixel(&sheet, 0, x, FRAME_HEIGHT - 2)[3] == 255);
        assert!(solid);
    }

    #[test]
    fn walk_frames_differ() {
        let sheet = CharacterLook::default().sheet();
        let frame = |f: u32| -> Vec<[u8; 4]> {
            (0..FRAME_HEIGHT)
                .flat_map(|y| (0..FRAME_WIDTH).map(move |x| (x, y)))
                .map(|(x, y)| pixel(&sheet, f, x, y))
                .collect()
        };
        assert_ne!(frame(2), frame(4));
        assert_ne!(frame(0), frame(2));
    }

    #[test]
    fn random_looks_are_deterministic() {
        assert_eq!(CharacterLook::random(7), CharacterLook::random(7));
        assert!(CharacterLook::random(7).hair.style < STYLE_COUNT);
    }

    #[test]
    fn animation_cycles_frames() {
        assert_eq!(Animation::Walk.frame_at(0.0), 2);
        assert_eq!(Animation::Walk.frame_at(0.1), 3);
        assert_eq!(Animation::Walk.frame_at(0.4), 2);
        assert_eq!(Animation::Jump.frame_at(3.0), 6);
    }
}
