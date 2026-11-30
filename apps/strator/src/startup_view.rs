use std::collections::HashMap;

use bevy::prelude::*;
use bevy_egui::{EguiContexts, EguiTextureHandle, egui};
use strator_project::{
    Align, ButtonLook, ButtonShape, CANVAS_HEIGHT, CANVAS_WIDTH, HoverEffect, Item, ItemKind,
    Pose2, Project, Screen, Skip, Startup, TextLook, darker, lighter,
};

use crate::draw;

use crate::i18n::t;
use crate::images::ImageCache;

pub type Textures = HashMap<String, (egui::TextureId, Vec2)>;

pub fn textures<'a>(
    names: impl IntoIterator<Item = &'a String>,
    project: &Project,
    cache: &mut ImageCache,
    images: &mut Assets<Image>,
    contexts: &mut EguiContexts,
) -> Textures {
    let mut found = Textures::new();
    for name in names {
        if let Some(handle) = cache.get(project, name, images) {
            let size = images.get(&handle).map_or(Vec2::ONE, |i| i.size_f32());
            let id = contexts.add_image(EguiTextureHandle::Strong(handle));
            found.insert(name.clone(), (id, size));
        }
    }
    found
}

pub fn used_assets(startup: &Startup) -> Vec<String> {
    let mut names: Vec<String> = startup
        .splashes
        .iter()
        .chain(startup.menu.iter())
        .flat_map(|s| s.items.iter())
        .filter_map(|i| i.kind.asset().map(str::to_string))
        .collect();
    names.sort();
    names.dedup();
    names
}

#[derive(Debug, Clone, Copy)]
pub struct Layout {
    pub canvas: egui::Rect,
    pub scale: f32,
    pub text_scale: f32,
}

impl Layout {
    pub fn fit(area: egui::Rect) -> Self {
        let scale = (area.width() / CANVAS_WIDTH)
            .min(area.height() / CANVAS_HEIGHT)
            .max(0.01);
        let size = egui::vec2(CANVAS_WIDTH * scale, CANVAS_HEIGHT * scale);
        Self {
            canvas: egui::Rect::from_center_size(area.center(), size),
            scale,
            text_scale: 1.0,
        }
    }

    pub fn rect(&self, rect: [f32; 4]) -> egui::Rect {
        let [x, y, w, h] = rect;
        egui::Rect::from_min_size(
            self.canvas.min + egui::vec2(x, y) * self.scale,
            egui::vec2(w, h) * self.scale,
        )
    }

    pub fn canvas_point(&self, pos: egui::Pos2) -> egui::Vec2 {
        (pos - self.canvas.min) / self.scale
    }
}

pub use crate::draw::rgb;

#[derive(Default, Clone, Copy)]
pub struct Frame<'a> {
    pub time: Option<f32>,
    pub hover: Option<&'a HashMap<u64, f32>>,
    pub pressed: Option<u64>,
    pub language: Option<&'a str>,
}

impl Frame<'_> {
    fn pose(&self, item: &Item) -> Pose2 {
        self.time
            .map_or_else(Pose2::default, |time| item.animation.pose(time))
    }

    fn hover(&self, id: u64) -> f32 {
        self.hover.and_then(|h| h.get(&id).copied()).unwrap_or(0.0)
    }
}

pub fn placed(layout: &Layout, item: &Item, pose: &Pose2) -> egui::Rect {
    let base = layout.rect(item.rect);
    let center = base.center() + egui::vec2(pose.offset[0], pose.offset[1]) * layout.scale;
    egui::Rect::from_center_size(center, base.size() * pose.scale.max(0.0))
}

pub fn item_area(layout: &Layout, item: &Item, time: Option<f32>) -> egui::Rect {
    let frame = Frame {
        time,
        ..Frame::default()
    };
    placed(layout, item, &frame.pose(item))
}

pub fn paint(
    painter: &egui::Painter,
    layout: &Layout,
    screen: &Screen,
    textures: &Textures,
    frame: &Frame,
) {
    painter.rect_filled(painter.clip_rect(), 0.0, rgb(screen.background));
    for item in &screen.items {
        let pose = frame.pose(item);
        if pose.opacity <= 0.001 || pose.scale <= 0.001 {
            continue;
        }
        let rect = placed(layout, item, &pose);
        let turn = draw::Turn::new(rect.center(), pose.rotation);
        let scale = layout.scale * pose.scale;
        match &item.kind {
            ItemKind::Text {
                size,
                color,
                align,
                look,
                ..
            } => {
                let text = item.kind.shown_text(frame.language).unwrap_or_default();
                let style = TextStyle {
                    size: size * scale * layout.text_scale,
                    color: *color,
                    align: *align,
                    look,
                    scale,
                    opacity: pose.opacity,
                    reveal: pose.reveal,
                    glow: pose.glow,
                };
                paint_text(painter, text, rect, turn, &style);
            }
            ItemKind::Image { asset } => match textures.get(asset) {
                Some((id, size)) => {
                    let fit = (rect.width() / size.x.max(1.0)).min(rect.height() / size.y.max(1.0));
                    let shown = egui::Rect::from_center_size(
                        rect.center(),
                        egui::vec2(size.x * fit, size.y * fit),
                    );
                    let tint = egui::Color32::WHITE.gamma_multiply(pose.opacity);
                    draw::image(painter, *id, shown, turn, tint);
                }
                None => {
                    let gray = egui::Color32::from_gray(60).gamma_multiply(pose.opacity);
                    draw::fill(painter, rect, 0.0, turn, gray, gray);
                    painter.text(
                        rect.center(),
                        egui::Align2::CENTER_CENTER,
                        "?",
                        egui::FontId::proportional(24.0),
                        egui::Color32::from_gray(180),
                    );
                }
            },
            ItemKind::Button {
                size,
                color,
                fill,
                look,
                ..
            } => {
                let text = item.kind.shown_text(frame.language).unwrap_or_default();
                let button = ButtonState {
                    hover: frame.hover(item.id),
                    pressed: frame.pressed == Some(item.id),
                    canvas_height: item.rect[3] * pose.scale,
                };
                let style = TextStyle {
                    size: size * scale * layout.text_scale,
                    color: *color,
                    align: Align::Center,
                    look: &look.text,
                    scale,
                    opacity: pose.opacity,
                    reveal: pose.reveal,
                    glow: 0.0,
                };
                paint_button(
                    painter, textures, rect, turn, *fill, look, &button, &pose, style, text,
                );
            }
        }
    }
}

struct TextStyle<'a> {
    size: f32,
    color: [u8; 3],
    align: Align,
    look: &'a TextLook,
    scale: f32,
    opacity: f32,
    reveal: f32,
    glow: f32,
}

fn paint_text(
    painter: &egui::Painter,
    text: &str,
    rect: egui::Rect,
    turn: draw::Turn,
    style: &TextStyle,
) {
    if text.is_empty() || style.size < 0.5 {
        return;
    }
    let font = egui::FontId::proportional(style.size);
    let layout = |text: String| {
        painter.layout(
            text,
            font.clone(),
            egui::Color32::WHITE,
            rect.width().max(1.0),
        )
    };
    let full = layout(text.to_string());
    let x = match style.align {
        Align::Left => rect.left(),
        Align::Center => rect.center().x - full.size().x * 0.5,
        Align::Right => rect.right() - full.size().x,
    };
    let top_left = egui::pos2(x, rect.center().y - full.size().y * 0.5);
    let galley = if style.reveal >= 1.0 {
        full
    } else {
        let count = text.chars().count();
        let shown = ((count as f32) * style.reveal).ceil() as usize;
        if shown == 0 {
            return;
        }
        layout(text.chars().take(shown).collect())
    };
    let look = style.look;
    let s = style.scale;
    let o = style.opacity;
    let put = |delta: egui::Vec2, color: egui::Color32| {
        draw::galley(painter, &galley, top_left + delta, turn, color);
    };
    if look.shadow.enabled {
        let offset = egui::vec2(look.shadow.offset[0], look.shadow.offset[1]) * s;
        let soft = look.shadow.softness * s * 0.5;
        let steps = if soft >= 1.0 { 8 } else { 1 };
        let alpha = o * look.shadow.opacity / steps as f32 * if steps > 1 { 2.0 } else { 1.0 };
        for delta in draw::ring(steps, soft) {
            put(
                offset + delta,
                draw::rgba(look.shadow.color, alpha.min(1.0)),
            );
        }
    }
    let glow = look.glow.max(style.glow * 12.0) * s;
    if glow >= 0.5 {
        let strength = if look.glow > 0.0 { 1.0 } else { style.glow };
        for radius in [glow, glow * 0.5] {
            for delta in draw::ring(12, radius) {
                put(delta, draw::rgba(look.glow_color, 0.12 * strength * o));
            }
        }
    }
    let depth = look.depth * s;
    if depth >= 0.5 {
        let [dx, dy] = look.depth_step();
        let steps = depth.ceil().min(48.0) as usize;
        for i in (1..=steps).rev() {
            let t = i as f32 / steps as f32;
            let color = darker(look.depth_color, 0.35 * t);
            put(egui::vec2(dx, dy) * depth * t, draw::rgba(color, o));
        }
    }
    let outline = look.outline * s;
    if outline >= 0.5 {
        for delta in draw::ring(12, outline) {
            put(delta, draw::rgba(look.outline_color, o));
        }
    }
    if look.highlight {
        let [dx, dy] = look.depth_step();
        let lift = s.max(1.0);
        put(
            egui::vec2(-dx, -dy) * lift,
            draw::rgba(lighter(style.color, 0.55), o),
        );
    }
    put(egui::Vec2::ZERO, draw::rgba(style.color, o));
}

struct ButtonState {
    hover: f32,
    pressed: bool,
    canvas_height: f32,
}

#[allow(clippy::too_many_arguments)]
fn paint_button(
    painter: &egui::Painter,
    textures: &Textures,
    rect: egui::Rect,
    turn: draw::Turn,
    fill: [u8; 3],
    look: &ButtonLook,
    state: &ButtonState,
    pose: &Pose2,
    mut text_style: TextStyle,
    text: &str,
) {
    let s = text_style.scale;
    let o = text_style.opacity;
    let hover = state.hover.clamp(0.0, 1.0);
    let mut rect = rect;
    let mut shadow_lift = 0.0;
    match look.hover {
        HoverEffect::Grow => rect = rect.scale_from_center(1.0 + 0.06 * hover),
        HoverEffect::Lift => {
            rect = rect.translate(egui::vec2(0.0, -4.0 * s * hover));
            shadow_lift = 4.0 * hover;
        }
        HoverEffect::None | HoverEffect::Glow => {}
    }
    let bevel = if look.shape == ButtonShape::Beveled {
        look.bevel.max(0.0) * s
    } else {
        0.0
    };
    let mut face = rect;
    if state.pressed {
        let push = if bevel > 0.0 { bevel } else { 2.0 * s };
        face = face.translate(egui::vec2(0.0, push));
    }
    let radius = look.shape.radius(look.radius, state.canvas_height) * s;
    let mut top = draw::mix(fill, look.hover_fill.unwrap_or(lighter(fill, 0.18)), hover);
    if state.pressed {
        top = look.press_fill.unwrap_or(darker(fill, 0.15));
    }
    let bottom = match look.gradient {
        Some(second) => draw::mix(
            second,
            look.hover_fill.map_or(lighter(second, 0.18), |_| top),
            hover,
        ),
        None if look.shape == ButtonShape::Beveled => darker(top, 0.12),
        None => top,
    };
    if look.shadow.enabled {
        let shadow = look.shadow;
        let offset = egui::vec2(shadow.offset[0], shadow.offset[1] + shadow_lift) * s;
        draw::soft(
            painter,
            rect.translate(offset + egui::vec2(0.0, bevel)),
            radius,
            turn,
            shadow.softness * s,
            shadow.color,
            shadow.opacity * o,
        );
    }
    let glow = pose.glow.max(if look.hover == HoverEffect::Glow {
        hover
    } else {
        0.0
    });
    if glow > 0.01 {
        draw::soft(
            painter,
            face,
            radius,
            turn,
            14.0 * s,
            lighter(fill, 0.5),
            0.6 * glow * o,
        );
    }
    let image = look.image.as_ref().and_then(|name| textures.get(name));
    match image {
        Some((id, size)) => {
            let shade = if state.pressed { 200 } else { 255 };
            let tint = egui::Color32::from_gray(shade).gamma_multiply(o);
            draw::nine_slice(
                painter,
                (*id, egui::vec2(size.x, size.y)),
                face,
                (look.slice * s, look.slice),
                turn,
                tint,
            );
        }
        None if look.shape == ButtonShape::Outline => {
            if hover > 0.0 || state.pressed {
                let wash = draw::rgba(top, 0.25 * hover.max(state.pressed as u8 as f32) * o);
                draw::fill(painter, face, radius, turn, wash, wash);
            }
            let width = look.border.max(2.0) * s;
            let color = if look.border > 0.0 {
                look.border_color
            } else {
                fill
            };
            draw::stroke(painter, face, radius, turn, width, draw::rgba(color, o));
        }
        None => {
            if bevel > 0.0 && !state.pressed {
                let side = draw::rgba(darker(fill, 0.4), o);
                draw::fill(
                    painter,
                    face.translate(egui::vec2(0.0, bevel)),
                    radius,
                    turn,
                    side,
                    side,
                );
            }
            draw::fill(
                painter,
                face,
                radius,
                turn,
                draw::rgba(top, o),
                draw::rgba(bottom, o),
            );
            if look.border > 0.0 {
                let width = look.border * s;
                draw::stroke(
                    painter,
                    face,
                    radius,
                    turn,
                    width,
                    draw::rgba(look.border_color, o),
                );
            }
        }
    }
    if let Some(hover_text) = look.hover_text {
        text_style.color = draw::mix(text_style.color, hover_text, hover);
    }
    paint_text(painter, text, face, turn, &text_style);
}

pub fn fade(painter: &egui::Painter, alpha: f32) {
    if alpha < 1.0 {
        let shade = ((1.0 - alpha).clamp(0.0, 1.0) * 255.0) as u8;
        painter.rect_filled(
            painter.clip_rect(),
            0.0,
            egui::Color32::from_black_alpha(shade),
        );
    }
}

pub fn strator_screen() -> Screen {
    let mut screen = Screen::splash("Strator", &t("made_with"));
    screen.background = [14, 16, 22];
    screen.duration = 2.5;
    screen.fade = 0.4;
    screen.skip = Skip::After(0.8);
    if let Some(ItemKind::Text { size, color, .. }) = screen.items.first_mut().map(|i| &mut i.kind)
    {
        *size = 30.0;
        *color = [150, 156, 170];
    }
    screen.items[0].rect = [340.0, 430.0, 600.0, 50.0];
    screen.add(
        [340.0, 480.0, 600.0, 110.0],
        ItemKind::Text {
            text: "Strator".into(),
            translations: Default::default(),
            size: 88.0,
            color: [240, 242, 248],
            align: Align::Center,
            look: TextLook::default(),
        },
    );
    screen
}

pub fn paint_strator(painter: &egui::Painter, layout: &Layout) {
    let plain = Layout {
        text_scale: 1.0,
        ..*layout
    };
    paint(
        painter,
        &plain,
        &strator_screen(),
        &Textures::new(),
        &Frame::default(),
    );
    let center = layout.canvas.min + egui::vec2(CANVAS_WIDTH * 0.5, 250.0) * layout.scale;
    let layers = [
        ([86, 150, 220], 60.0),
        ([226, 206, 150], 10.0),
        ([118, 190, 104], -40.0),
    ];
    for (color, offset) in layers {
        slab(
            painter,
            center + egui::vec2(0.0, offset * layout.scale),
            layout.scale,
            color,
        );
    }
}

fn slab(painter: &egui::Painter, center: egui::Pos2, scale: f32, color: [u8; 3]) {
    let w = 120.0 * scale;
    let h = 60.0 * scale;
    let depth = 28.0 * scale;
    let top = center + egui::vec2(0.0, -h);
    let right = center + egui::vec2(w, 0.0);
    let bottom = center + egui::vec2(0.0, h);
    let left = center + egui::vec2(-w, 0.0);
    let down = egui::vec2(0.0, depth);
    let shade = |amount: f32| {
        egui::Color32::from_rgb(
            (color[0] as f32 * amount) as u8,
            (color[1] as f32 * amount) as u8,
            (color[2] as f32 * amount) as u8,
        )
    };
    painter.add(egui::Shape::convex_polygon(
        vec![left, bottom, bottom + down, left + down],
        shade(0.78),
        egui::Stroke::NONE,
    ));
    painter.add(egui::Shape::convex_polygon(
        vec![bottom, right, right + down, bottom + down],
        shade(0.62),
        egui::Stroke::NONE,
    ));
    painter.add(egui::Shape::convex_polygon(
        vec![top, right, bottom, left],
        rgb(color),
        egui::Stroke::NONE,
    ));
}
