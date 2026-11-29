use std::collections::HashMap;

use bevy_egui::egui;
use strator_library::character::{
    CharacterLook, FRAME_COUNT, FRAME_HEIGHT, FRAME_WIDTH, Part, STYLE_COUNT,
};

use super::Workspace;
use crate::workspace::{self, LookTarget, SceneDoc};

pub type Previews = HashMap<CharacterLook, egui::TextureId>;

pub type ShowLook<'a> = &'a dyn Fn(&mut egui::Ui, &CharacterLook, f32) -> Option<egui::Response>;

pub enum LibraryAction {
    AddToScene { name: String, look: CharacterLook },
}

pub fn wanted_previews(ws: &Workspace) -> Vec<CharacterLook> {
    let mut looks: Vec<CharacterLook> = ws.selected_look().into_iter().collect();
    if ws.library_open {
        looks.extend(ws.target_look());
        looks.extend(ws.characters.characters.iter().map(|c| c.look));
    }
    looks
}

fn preview_size(height: f32) -> egui::Vec2 {
    egui::vec2(height * FRAME_WIDTH as f32 / FRAME_HEIGHT as f32, height)
}

pub fn sprite_preview(
    ui: &mut egui::Ui,
    previews: &Previews,
    look: &CharacterLook,
    height: f32,
) -> Option<egui::Response> {
    let id = previews.get(look)?;
    Some(
        ui.add(
            egui::Image::new(egui::load::SizedTexture::new(*id, preview_size(height)))
                .uv(egui::Rect::from_min_max(
                    egui::pos2(0.0, 0.0),
                    egui::pos2(1.0 / FRAME_COUNT as f32, 1.0),
                ))
                .sense(egui::Sense::click()),
        ),
    )
}

pub fn section_title(ui: &mut egui::Ui, title: &str, add_contents: impl FnOnce(&mut egui::Ui)) {
    titled(ui, egui::RichText::new(title).strong(), add_contents);
}

pub fn subsection_title(ui: &mut egui::Ui, title: &str, add_contents: impl FnOnce(&mut egui::Ui)) {
    let text = egui::RichText::new(title.to_uppercase())
        .small()
        .strong()
        .color(ui.visuals().weak_text_color());
    titled(ui, text, add_contents);
}

fn titled(ui: &mut egui::Ui, title: egui::RichText, add_contents: impl FnOnce(&mut egui::Ui)) {
    ui.horizontal(|ui| {
        ui.label(title);
        ui.with_layout(
            egui::Layout::right_to_left(egui::Align::Center),
            add_contents,
        );
    });
}

pub fn character_menu<S: SceneDoc>(
    ui: &mut egui::Ui,
    ws: &workspace::Workspace<S>,
) -> Option<LibraryAction> {
    let mut action = None;
    if ui.button("Random character").clicked() {
        action = Some(LibraryAction::AddToScene {
            name: "Character".into(),
            look: CharacterLook::random(ws.random_seed()),
        });
        ui.close();
    }
    ui.menu_button("From library", |ui| {
        if ws.characters.characters.is_empty() {
            ui.weak("No saved characters yet.");
        }
        for character in &ws.characters.characters {
            if ui.button(&character.name).clicked() {
                action = Some(LibraryAction::AddToScene {
                    name: character.name.clone(),
                    look: character.look,
                });
                ui.close();
            }
        }
    });
    action
}

pub fn characters_section<S: SceneDoc>(ui: &mut egui::Ui, ws: &mut workspace::Workspace<S>) {
    subsection_title(ui, "Characters", |ui| {
        if ui
            .small_button("+")
            .on_hover_text("Create a character for the library")
            .clicked()
        {
            ws.start_draft();
        }
    });
    if ws.characters.characters.is_empty() {
        ui.weak("No saved characters yet.");
    }
    let current = ws.library_open.then(|| ws.look_target()).flatten();
    let mut picked = None;
    for character in &ws.characters.characters {
        let active = current == Some(LookTarget::Saved(character.id));
        if ui
            .selectable_label(active, &character.name)
            .on_hover_text("Edit in the character library")
            .clicked()
        {
            picked = Some(character.id);
        }
    }
    if let Some(id) = picked {
        ws.edit_character(id);
    }
}

pub fn window<S: SceneDoc>(
    ctx: &egui::Context,
    ws: &mut workspace::Workspace<S>,
    show: ShowLook,
) -> Option<LibraryAction> {
    let mut open = ws.library_open;
    let mut action = None;
    egui::Window::new("Character library")
        .open(&mut open)
        .default_width(640.0)
        .resizable(true)
        .show(ctx, |ui| {
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(170.0);
                    saved_list(ui, ws, show);
                });
                ui.separator();
                ui.vertical(|ui| {
                    action = style_editor(ui, ws, show);
                });
            });
        });
    if !open {
        ws.library_draft = None;
    }
    ws.library_open = open;
    action
}

fn saved_list<S: SceneDoc>(ui: &mut egui::Ui, ws: &mut workspace::Workspace<S>, show: ShowLook) {
    ui.strong("Saved characters");
    ui.horizontal_wrapped(|ui| {
        if ui
            .small_button("+ New")
            .on_hover_text("Create a new character")
            .clicked()
        {
            ws.start_draft();
        }
        let selected = ws.selected_look();
        if ui
            .add_enabled(
                selected.is_some(),
                egui::Button::new("Save selected").small(),
            )
            .on_hover_text("Save the look of the character selected in the scene")
            .clicked()
            && let Some(look) = selected
        {
            ws.save_character("Character", look);
        }
    });
    ui.add_space(4.0);
    let current = ws.look_target();
    if let Some(id) = ws.selected.filter(|id| ws.scene.character(*id).is_some())
        && ui
            .selectable_label(current == Some(LookTarget::Entity(id)), "Selected in scene")
            .clicked()
    {
        ws.library_draft = None;
        ws.library_edit = None;
    }
    if ws.characters.characters.is_empty() {
        ui.weak("No saved characters yet.");
    }
    let mut picked = None;
    egui::ScrollArea::vertical()
        .id_salt("saved_characters")
        .max_height(360.0)
        .show(ui, |ui| {
            for character in &ws.characters.characters {
                let active = current == Some(LookTarget::Saved(character.id));
                let clicked = ui
                    .horizontal(|ui| {
                        let thumb = show(ui, &character.look, 36.0).is_some_and(|r| r.clicked());
                        let label = ui.selectable_label(active, &character.name).clicked();
                        thumb || label
                    })
                    .inner;
                if clicked {
                    picked = Some(character.id);
                }
            }
        });
    if let Some(id) = picked {
        ws.edit_character(id);
    }
}

fn style_editor<S: SceneDoc>(
    ui: &mut egui::Ui,
    ws: &mut workspace::Workspace<S>,
    show: ShowLook,
) -> Option<LibraryAction> {
    let Some(target) = ws.look_target() else {
        ui.weak("Create a character with + New, or select a character in the scene.");
        return None;
    };
    let mut look = ws.target_look()?;
    let mut action = None;
    ui.horizontal_top(|ui| {
        if show(ui, &look, 220.0).is_none() {
            ui.allocate_space(preview_size(220.0));
        }
        ui.vertical(|ui| {
            match target {
                LookTarget::Draft => {
                    if let Some((name, _)) = &mut ws.library_draft {
                        ui.horizontal(|ui| {
                            ui.label("Name");
                            ui.text_edit_singleline(name);
                        });
                    }
                }
                LookTarget::Saved(id) => {
                    if let Some(character) = ws.characters.get_mut(id) {
                        ui.horizontal(|ui| {
                            ui.label("Name");
                            ui.text_edit_singleline(&mut character.name);
                        });
                    }
                }
                LookTarget::Entity(_) => {
                    ui.strong("Character selected in the scene");
                }
            }
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                if ui.button("Randomize").clicked() {
                    look = CharacterLook::random(ws.random_seed());
                }
                match target {
                    LookTarget::Draft => {
                        if ui.button("Save to library").clicked() {
                            ws.set_target_look(look);
                            ws.save_draft();
                        }
                        if ui.button("Discard").clicked() {
                            ws.library_draft = None;
                        }
                    }
                    LookTarget::Saved(id) => {
                        let name = ws
                            .characters
                            .get(id)
                            .map_or_else(String::new, |c| c.name.clone());
                        if ui
                            .add_enabled(ws.current.is_some(), egui::Button::new("Add to scene"))
                            .clicked()
                        {
                            action = Some(LibraryAction::AddToScene {
                                name: name.clone(),
                                look,
                            });
                        }
                        let selected = ws.selected.filter(|id| ws.scene.has_character_slot(*id));
                        if ui
                            .add_enabled(selected.is_some(), egui::Button::new("Apply to selected"))
                            .on_hover_text("Give this look to the entity selected in the scene")
                            .clicked()
                            && let Some(entity) = selected
                        {
                            ws.scene.set_character(entity, Some(look));
                        }
                        if ui.button("Duplicate").clicked() {
                            ws.save_character(&name, look);
                        }
                        if ui.button("Delete").clicked() {
                            ws.delete_character(id);
                        }
                    }
                    LookTarget::Entity(_) => {
                        if ui.button("Save to library").clicked() {
                            ws.save_character("Character", look);
                        }
                    }
                }
            });
        });
    });
    if ws.look_target() != Some(target) {
        return action;
    }
    ui.separator();
    ui.horizontal_wrapped(|ui| {
        for part in Part::ALL {
            ui.selectable_value(&mut ws.library_part, part, part.label());
        }
    });
    let part = ws.library_part;
    ui.horizontal_wrapped(|ui| {
        ui.label("Style");
        for style in 0..STYLE_COUNT {
            let current = look.slot(part).style == style;
            if ui
                .selectable_label(current, part.style_name(style))
                .clicked()
            {
                look = look.with_style(part, style);
            }
        }
    });
    ui.horizontal_wrapped(|ui| {
        ui.label("Color");
        for color in part.palette() {
            let [r, g, b] = *color;
            let swatch = egui::Button::new("")
                .fill(egui::Color32::from_rgb(r, g, b))
                .min_size(egui::vec2(18.0, 18.0));
            if ui.add(swatch).clicked() {
                look.slot_mut(part).color = *color;
            }
        }
        let mut color = look.slot(part).color;
        if ui.color_edit_button_srgb(&mut color).changed() {
            look.slot_mut(part).color = color;
        }
    });
    if ws.target_look() != Some(look) {
        ws.set_target_look(look);
    }
    action
}

pub fn inspector_section<S: SceneDoc>(
    ui: &mut egui::Ui,
    ws: &mut workspace::Workspace<S>,
    show: ShowLook,
) {
    let Some(id) = ws.selected else { return };
    if !ws.scene.has_character_slot(id) {
        return;
    }
    let Some(mut look) = ws.scene.character(id) else {
        if ui
            .button("Make character")
            .on_hover_text("Use a character from the library")
            .clicked()
        {
            ws.scene.make_character(id);
        }
        return;
    };
    ui.strong("Character");
    let mut remove = false;
    ui.horizontal(|ui| {
        show(ui, &look, 96.0);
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
            look = CharacterLook::random(ws.random_seed());
        }
        if ui.button("Library...").clicked() {
            ws.library_draft = None;
            ws.library_edit = None;
            ws.library_open = true;
        }
        if ui.button("Save to library").clicked() {
            ws.save_character("Character", look);
        }
        if ui.button("Remove character").clicked() {
            remove = true;
        }
    });
    if remove {
        ws.scene.set_character(id, None);
    } else if ws.scene.character(id) != Some(look) {
        ws.scene.set_character(id, Some(look));
    }
}
