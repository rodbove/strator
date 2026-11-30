use std::collections::HashMap;

use bevy::prelude::*;
use bevy_egui::{EguiContexts, EguiTextureHandle, egui};
use strator_project::{
    Align, CANVAS_HEIGHT, CANVAS_WIDTH, ItemKind, Project, Screen, Skip, Startup,
};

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
        .filter_map(|i| match &i.kind {
            ItemKind::Image { asset } => Some(asset.clone()),
            _ => None,
        })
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

pub fn rgb(color: [u8; 3]) -> egui::Color32 {
    egui::Color32::from_rgb(color[0], color[1], color[2])
}

fn lighter(color: [u8; 3], amount: f32) -> egui::Color32 {
    let mix = |c: u8| (c as f32 + (255.0 - c as f32) * amount) as u8;
    egui::Color32::from_rgb(mix(color[0]), mix(color[1]), mix(color[2]))
}

pub fn paint(
    painter: &egui::Painter,
    layout: &Layout,
    screen: &Screen,
    textures: &Textures,
    highlight: Option<u64>,
    language: Option<&str>,
) {
    painter.rect_filled(painter.clip_rect(), 0.0, rgb(screen.background));
    for item in &screen.items {
        let rect = layout.rect(item.rect);
        let clipped = painter.with_clip_rect(rect.intersect(painter.clip_rect()));
        match &item.kind {
            ItemKind::Text {
                size, color, align, ..
            } => {
                let text = item.kind.shown_text(language).unwrap_or_default();
                let galley = clipped.layout(
                    text.to_string(),
                    egui::FontId::proportional((size * layout.scale * layout.text_scale).max(1.0)),
                    rgb(*color),
                    rect.width(),
                );
                let x = match align {
                    Align::Left => rect.left(),
                    Align::Center => rect.center().x - galley.size().x * 0.5,
                    Align::Right => rect.right() - galley.size().x,
                };
                let y = rect.center().y - galley.size().y * 0.5;
                clipped.galley(egui::pos2(x, y), galley, rgb(*color));
            }
            ItemKind::Image { asset } => match textures.get(asset) {
                Some((id, size)) => {
                    let fit = (rect.width() / size.x.max(1.0)).min(rect.height() / size.y.max(1.0));
                    let shown = egui::Rect::from_center_size(
                        rect.center(),
                        egui::vec2(size.x * fit, size.y * fit),
                    );
                    clipped.image(
                        *id,
                        shown,
                        egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                        egui::Color32::WHITE,
                    );
                }
                None => {
                    clipped.rect_filled(rect, 0.0, egui::Color32::from_gray(60));
                    clipped.text(
                        rect.center(),
                        egui::Align2::CENTER_CENTER,
                        "?",
                        egui::FontId::proportional(24.0),
                        egui::Color32::from_gray(180),
                    );
                }
            },
            ItemKind::Button {
                size, color, fill, ..
            } => {
                let text = item.kind.shown_text(language).unwrap_or_default();
                let active = highlight == Some(item.id);
                let fill = if active {
                    lighter(*fill, 0.18)
                } else {
                    rgb(*fill)
                };
                clipped.rect_filled(rect, 10.0 * layout.scale, fill);
                if active {
                    clipped.rect_stroke(
                        rect.shrink(1.0),
                        10.0 * layout.scale,
                        egui::Stroke::new(2.0 * layout.scale.max(0.5), lighter(*color, 0.0)),
                        egui::StrokeKind::Inside,
                    );
                }
                clipped.text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    text,
                    egui::FontId::proportional((size * layout.scale * layout.text_scale).max(1.0)),
                    rgb(*color),
                );
            }
        }
    }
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
        None,
        None,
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
