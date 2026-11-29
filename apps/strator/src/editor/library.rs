use std::collections::HashMap;

use bevy::prelude::*;
use bevy_egui::egui;
use strator_library::character::{
    CharacterLook, FRAME_COUNT, FRAME_HEIGHT, FRAME_WIDTH, Part, STYLE_COUNT,
};
use strator_project::Entity2d;

use super::Workspace;

pub type Previews = HashMap<CharacterLook, egui::TextureId>;

pub fn selected_look(ws: &Workspace) -> Option<CharacterLook> {
    ws.selected
        .and_then(|id| ws.scene.get(id))
        .and_then(|entity| entity.character)
}

pub fn wanted_previews(ws: &Workspace) -> Vec<CharacterLook> {
    let base = selected_look(ws);
    let mut looks: Vec<CharacterLook> = base.into_iter().collect();
    if ws.library_open {
        let base = base.unwrap_or_default();
        looks.extend((0..STYLE_COUNT).map(|style| base.with_style(ws.library_part, style)));
    }
    looks
}

pub fn preview(
    ui: &mut egui::Ui,
    previews: &Previews,
    look: &CharacterLook,
    height: f32,
) -> egui::Response {
    let width = height * FRAME_WIDTH as f32 / FRAME_HEIGHT as f32;
    match previews.get(look) {
        Some(id) => ui.add(
            egui::Image::new(egui::load::SizedTexture::new(
                *id,
                egui::vec2(width, height),
            ))
            .uv(egui::Rect::from_min_max(
                egui::pos2(0.0, 0.0),
                egui::pos2(1.0 / FRAME_COUNT as f32, 1.0),
            ))
            .sense(egui::Sense::click()),
        ),
        None => ui.allocate_response(egui::vec2(width, height), egui::Sense::click()),
    }
}

pub fn set_selected_look(ws: &mut Workspace, look: CharacterLook) {
    if let Some(entity) = ws.selected.and_then(|id| ws.scene.get_mut(id)) {
        entity.character = Some(look);
    }
}

pub fn random_seed(ws: &Workspace) -> u64 {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos() as u64);
    nanos ^ ws.scene.next_id().wrapping_mul(0x9E37_79B9)
}

pub fn add_character(ws: &mut Workspace, position: Vec2) {
    let look = CharacterLook::random(random_seed(ws));
    ws.add_entity(Entity2d::npc(position, look));
}

pub fn window(ctx: &egui::Context, ws: &mut Workspace, previews: &Previews) {
    let mut open = ws.library_open;
    egui::Window::new("Character library")
        .open(&mut open)
        .default_width(420.0)
        .resizable(false)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                for part in Part::ALL {
                    ui.selectable_value(&mut ws.library_part, part, part.label());
                }
            });
            ui.separator();
            let selected = selected_look(ws);
            let base = selected.unwrap_or_default();
            let part = ws.library_part;
            ui.horizontal(|ui| {
                for style in 0..STYLE_COUNT {
                    let look = base.with_style(part, style);
                    let current = selected.is_some_and(|s| s.slot(part).style == style);
                    ui.vertical(|ui| {
                        ui.set_width(72.0);
                        let frame = egui::Frame::new()
                            .inner_margin(4.0)
                            .corner_radius(4.0)
                            .stroke(if current {
                                ui.visuals().selection.stroke
                            } else {
                                egui::Stroke::NONE
                            });
                        let clicked = frame
                            .show(ui, |ui| preview(ui, previews, &look, 96.0).clicked())
                            .inner;
                        ui.label(part.style_name(style));
                        if clicked && selected.is_some() {
                            set_selected_look(ws, look);
                        }
                    });
                }
            });
            ui.separator();
            match selected {
                Some(mut look) => {
                    ui.horizontal_wrapped(|ui| {
                        ui.label("Color");
                        for color in part.palette() {
                            let [r, g, b] = *color;
                            let swatch = egui::Button::new("")
                                .fill(egui::Color32::from_rgb(r, g, b))
                                .min_size(egui::vec2(18.0, 18.0));
                            if ui.add(swatch).clicked() {
                                look.slot_mut(part).color = *color;
                                set_selected_look(ws, look);
                            }
                        }
                        let mut color = look.slot(part).color;
                        if ui.color_edit_button_srgb(&mut color).changed() {
                            look.slot_mut(part).color = color;
                            set_selected_look(ws, look);
                        }
                    });
                    if ui.button("Randomize").clicked() {
                        set_selected_look(ws, CharacterLook::random(random_seed(ws)));
                    }
                }
                None => {
                    ui.weak("Select a character in the scene to change its look.");
                }
            }
        });
    ws.library_open = open;
}

pub fn inspector_section(ui: &mut egui::Ui, ws: &mut Workspace, previews: &Previews) {
    let Some(id) = ws.selected else { return };
    let Some(entity) = ws.scene.get(id) else {
        return;
    };
    let Some(mut look) = entity.character else {
        if ui
            .button("Make character")
            .on_hover_text("Use a pixel art character from the library")
            .clicked()
            && let Some(entity) = ws.scene.get_mut(id)
        {
            entity.character = Some(CharacterLook::default());
            entity.color = [1.0, 1.0, 1.0];
        }
        return;
    };
    ui.strong("Character");
    ui.horizontal(|ui| {
        preview(ui, previews, &look, 96.0);
        ui.vertical(|ui| {
            egui::Grid::new("character")
                .num_columns(3)
                .spacing([6.0, 4.0])
                .show(ui, |ui| {
                    for part in Part::ALL {
                        ui.label(part.label());
                        let slot = look.slot(part);
                        let mut style = slot.style;
                        egui::ComboBox::from_id_salt(("style", part.label()))
                            .width(96.0)
                            .selected_text(part.style_name(style))
                            .show_ui(ui, |ui| {
                                for s in 0..STYLE_COUNT {
                                    ui.selectable_value(&mut style, s, part.style_name(s));
                                }
                            });
                        if style != slot.style {
                            look = look.with_style(part, style);
                        }
                        let mut color = look.slot(part).color;
                        if ui.color_edit_button_srgb(&mut color).changed() {
                            look.slot_mut(part).color = color;
                        }
                        ui.end_row();
                    }
                });
        });
    });
    ui.horizontal_wrapped(|ui| {
        if ui.button("Randomize").clicked() {
            look = CharacterLook::random(random_seed(ws));
        }
        if ui.button("Library...").clicked() {
            ws.library_open = true;
        }
        if ui.button("Remove character").clicked()
            && let Some(entity) = ws.scene.get_mut(id)
        {
            entity.character = None;
        }
    });
    if let Some(entity) = ws.scene.get_mut(id)
        && entity.character.is_some()
        && entity.character != Some(look)
    {
        entity.character = Some(look);
    }
}
