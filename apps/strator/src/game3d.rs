use std::collections::BTreeMap;

use bevy::prelude::*;
use bevy_egui::egui;
use strator_physics3d::Aabb;
use strator_project::SettingsStyle;

use crate::draw;
use crate::i18n::t;

const SPIN_SPEED: f32 = 1.6;
const BOB_HEIGHT: f32 = 0.08;
const BOB_SPEED: f32 = 2.4;
const REACH: f32 = 0.15;

#[derive(Component)]
pub struct Pickup3d {
    pub item: String,
    pub amount: u32,
    pub base: Vec3,
    pub size: Vec3,
}

#[derive(Debug, Clone, Default)]
pub struct Inventory {
    counts: BTreeMap<String, u32>,
}

impl Inventory {
    pub fn new(names: &[String]) -> Self {
        Self {
            counts: names.iter().map(|n| (n.clone(), 0)).collect(),
        }
    }

    pub fn add(&mut self, item: &str, amount: u32) {
        let item = item.trim();
        if item.is_empty() {
            return;
        }
        *self.counts.entry(item.to_string()).or_insert(0) += amount;
    }

    pub fn iter(&self) -> impl Iterator<Item = (&String, &u32)> {
        self.counts.iter()
    }
}

pub fn spin_pickups(time: &Time, pickups: &mut Query<(&Pickup3d, &mut Transform)>) {
    let now = time.elapsed_secs();
    for (pickup, mut transform) in pickups {
        let phase = pickup.base.x + pickup.base.z;
        transform.translation =
            pickup.base + Vec3::Y * (BOB_HEIGHT * (now * BOB_SPEED + phase).sin() + BOB_HEIGHT);
        transform.rotation = Quat::from_rotation_y(now * SPIN_SPEED + phase);
    }
}

pub fn touches(player: &Aabb, pickup: &Pickup3d) -> bool {
    player.overlaps(&Aabb::new(pickup.base, pickup.size + Vec3::splat(REACH)))
}

pub struct Hud<'a> {
    pub inventory: &'a Inventory,
    pub style: &'a SettingsStyle,
}

pub fn paint_hud(ctx: &egui::Context, viewport: egui::Rect, hud: &Hud) {
    let mut lines: Vec<(String, String)> = Vec::new();
    for (item, count) in hud.inventory.iter() {
        lines.push((item.clone(), count.to_string()));
    }
    if lines.is_empty() {
        return;
    }
    let style = hud.style;
    let layer = egui::LayerId::new(egui::Order::Middle, egui::Id::new("game_hud"));
    let painter = ctx.layer_painter(layer).with_clip_rect(viewport);
    let font = egui::FontId::proportional(16.0);
    let pad = 10.0;
    let row = 22.0;
    let galleys: Vec<_> = lines
        .iter()
        .map(|(label, value)| {
            (
                painter.layout_no_wrap(label.clone(), font.clone(), draw::rgb(style.text)),
                painter.layout_no_wrap(value.clone(), font.clone(), draw::rgb(style.accent)),
            )
        })
        .collect();
    let label_width = galleys.iter().map(|(l, _)| l.size().x).fold(0.0, f32::max);
    let value_width = galleys.iter().map(|(_, v)| v.size().x).fold(0.0, f32::max);
    let title = painter.layout_no_wrap(
        t("hud_items"),
        egui::FontId::proportional(13.0),
        draw::rgb(style.text).gamma_multiply(0.7),
    );
    let width = (label_width + value_width + 24.0).max(title.size().x) + pad * 2.0;
    let height = title.size().y + 4.0 + row * galleys.len() as f32 + pad * 2.0;
    let rect = egui::Rect::from_min_size(
        viewport.min + egui::vec2(12.0, 12.0),
        egui::vec2(width, height),
    );
    painter.rect_filled(rect, 8.0, draw::rgba(style.panel, 0.85));
    let mut y = rect.top() + pad;
    painter.galley(
        egui::pos2(rect.left() + pad, y),
        title,
        egui::Color32::WHITE,
    );
    y += 18.0;
    for (label, value) in galleys {
        painter.galley(
            egui::pos2(rect.left() + pad, y),
            label,
            egui::Color32::WHITE,
        );
        painter.galley(
            egui::pos2(rect.right() - pad - value.size().x, y),
            value,
            egui::Color32::WHITE,
        );
        y += row;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_items() {
        let mut inventory = Inventory::new(&["Rope".to_string()]);
        inventory.add("Rope", 2);
        inventory.add(" Food ", 1);
        inventory.add("", 5);
        let counts: Vec<_> = inventory.iter().map(|(k, v)| (k.as_str(), *v)).collect();
        assert_eq!(counts, [("Food", 1), ("Rope", 2)]);
    }

    #[test]
    fn touches_a_near_pickup() {
        let pickup = Pickup3d {
            item: "Rope".into(),
            amount: 1,
            base: Vec3::new(0.0, 0.2, 0.0),
            size: Vec3::splat(0.4),
        };
        let near = Aabb::new(Vec3::new(0.5, 0.9, 0.0), Vec3::new(0.5, 1.8, 0.5));
        let far = Aabb::new(Vec3::new(3.0, 0.9, 0.0), Vec3::new(0.5, 1.8, 0.5));
        assert!(touches(&near, &pickup));
        assert!(!touches(&far, &pickup));
    }
}
