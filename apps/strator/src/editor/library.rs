use std::collections::HashMap;

use bevy_egui::egui;
use strator_library::character::{
    CharacterLook, FRAME_COUNT, FRAME_HEIGHT, FRAME_WIDTH, Part, STYLE_COUNT,
};

use strator_library::motion::MotionSet;

use super::Workspace;
use crate::i18n::{self, t};
use crate::workspace::{self, LookTarget, SceneDoc};

pub type Previews = HashMap<CharacterLook, egui::TextureId>;

pub type ShowLook<'a> = &'a dyn Fn(&mut egui::Ui, &CharacterLook, f32) -> Option<egui::Response>;

pub type Extra<'a, S> = &'a mut dyn FnMut(&mut egui::Ui, &mut workspace::Workspace<S>);

pub enum LibraryAction {
    AddToScene {
        name: String,
        look: CharacterLook,
        motions: MotionSet,
    },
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
    if ui.button(t("random_character")).clicked() {
        action = Some(LibraryAction::AddToScene {
            name: t("character"),
            look: CharacterLook::random(ws.random_seed()),
            motions: MotionSet::default(),
        });
        ui.close();
    }
    ui.menu_button(t("from_library"), |ui| {
        if ws.characters.characters.is_empty() {
            ui.weak(t("no_saved_characters_yet"));
        }
        for character in &ws.characters.characters {
            if ui.button(&character.name).clicked() {
                action = Some(LibraryAction::AddToScene {
                    name: character.name.clone(),
                    look: character.look,
                    motions: character.motions.clone(),
                });
                ui.close();
            }
        }
    });
    action
}

pub fn shared_button<S: SceneDoc>(ui: &mut egui::Ui, ws: &mut workspace::Workspace<S>) {
    if ui
        .small_button(t("shared_library"))
        .on_hover_text(t("shared_library_hint"))
        .clicked()
    {
        ws.shared_open = !ws.shared_open;
    }
}

pub fn characters_section<S: SceneDoc>(ui: &mut egui::Ui, ws: &mut workspace::Workspace<S>) {
    subsection_title(ui, &t("characters"), |ui| {
        if ui
            .small_button("+")
            .on_hover_text(t("create_a_character_for_the_library"))
            .clicked()
        {
            ws.start_draft();
        }
    });
    if ws.characters.characters.is_empty() {
        ui.weak(t("no_saved_characters_yet"));
    }
    let current = ws.library_open.then(|| ws.look_target()).flatten();
    let mut picked = None;
    for character in &ws.characters.characters {
        let active = current == Some(LookTarget::Saved(character.id));
        if ui
            .selectable_label(active, &character.name)
            .on_hover_text(t("edit_in_the_character_library"))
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
    extra: Extra<S>,
) -> Option<LibraryAction> {
    let mut open = ws.library_open;
    let mut action = None;
    egui::Window::new(t("character_library"))
        .id(egui::Id::new("character_library"))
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
                    if matches!(
                        ws.look_target(),
                        Some(LookTarget::Saved(_) | LookTarget::Entity(_))
                    ) {
                        extra(ui, ws);
                    }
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
    ui.strong(t("saved_characters"));
    ui.horizontal_wrapped(|ui| {
        if ui
            .small_button(t("add_new"))
            .on_hover_text(t("create_a_new_character"))
            .clicked()
        {
            ws.start_draft();
        }
        let selected = ws.selected_look();
        if ui
            .add_enabled(
                selected.is_some(),
                egui::Button::new(t("save_selected")).small(),
            )
            .on_hover_text(t("save_the_look_of_the_character_selected"))
            .clicked()
            && let Some(look) = selected
        {
            ws.save_character(&t("character"), look);
        }
    });
    ui.add_space(4.0);
    let current = ws.look_target();
    if let Some(id) = ws.selected.filter(|id| ws.scene.character(*id).is_some())
        && ui
            .selectable_label(
                current == Some(LookTarget::Entity(id)),
                t("selected_in_scene"),
            )
            .clicked()
    {
        ws.library_draft = None;
        ws.library_edit = None;
    }
    if ws.characters.characters.is_empty() {
        ui.weak(t("no_saved_characters_yet"));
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
        ui.weak(t("create_a_character_with_new_or_select_a"));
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
                            ui.label(t("name"));
                            ui.text_edit_singleline(name);
                        });
                    }
                }
                LookTarget::Saved(id) => {
                    if let Some(character) = ws.characters.get_mut(id) {
                        ui.horizontal(|ui| {
                            ui.label(t("name"));
                            ui.text_edit_singleline(&mut character.name);
                        });
                    }
                }
                LookTarget::Entity(_) => {
                    ui.strong(t("character_selected_in_the_scene"));
                }
            }
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                if ui.button(t("randomize")).clicked() {
                    look = CharacterLook::random(ws.random_seed());
                }
                match target {
                    LookTarget::Draft => {
                        if ui.button(t("save_to_library")).clicked() {
                            ws.set_target_look(look);
                            ws.save_draft();
                        }
                        if ui.button(t("discard")).clicked() {
                            ws.library_draft = None;
                        }
                    }
                    LookTarget::Saved(id) => {
                        let name = ws
                            .characters
                            .get(id)
                            .map_or_else(String::new, |c| c.name.clone());
                        let motions = ws
                            .characters
                            .get(id)
                            .map(|c| c.motions.clone())
                            .unwrap_or_default();
                        if ui
                            .add_enabled(ws.current.is_some(), egui::Button::new(t("add_to_scene")))
                            .clicked()
                        {
                            action = Some(LibraryAction::AddToScene {
                                name: name.clone(),
                                look,
                                motions: motions.clone(),
                            });
                        }
                        let selected = ws.selected.filter(|id| ws.scene.has_character_slot(*id));
                        if ui
                            .add_enabled(
                                selected.is_some(),
                                egui::Button::new(t("apply_to_selected")),
                            )
                            .on_hover_text(t("give_this_look_to_the_entity_selected_in"))
                            .clicked()
                            && let Some(entity) = selected
                        {
                            ws.scene.set_character(entity, Some(look));
                            ws.scene.set_motions(entity, motions.clone());
                        }
                        if ui.button(t("duplicate")).clicked() {
                            ws.save_character_with(&name, look, motions);
                        }
                        if ui
                            .button(t("export"))
                            .on_hover_text(t("export_hint"))
                            .clicked()
                        {
                            ws.export_character(id);
                        }
                        if ui.button(t("delete")).clicked() {
                            ws.delete_character(id);
                        }
                    }
                    LookTarget::Entity(entity) => {
                        if ui.button(t("save_to_library")).clicked() {
                            let motions = ws.scene.motions(entity).unwrap_or_default();
                            ws.save_character_with(&t("character"), look, motions);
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
            ui.selectable_value(&mut ws.library_part, part, i18n::part(part));
        }
    });
    let part = ws.library_part;
    ui.horizontal_wrapped(|ui| {
        ui.label(t("style"));
        for style in 0..STYLE_COUNT {
            let current = look.slot(part).style == style;
            if ui
                .selectable_label(current, i18n::style(part, style))
                .clicked()
            {
                look = look.with_style(part, style);
            }
        }
    });
    ui.horizontal_wrapped(|ui| {
        ui.label(t("color"));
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
            .button(t("make_character"))
            .on_hover_text(t("use_a_character_from_the_library"))
            .clicked()
        {
            ws.scene.make_character(id);
        }
        return;
    };
    ui.strong(t("character"));
    let mut remove = false;
    ui.horizontal(|ui| {
        show(ui, &look, 96.0);
        ui.vertical(|ui| {
            egui::Grid::new("character")
                .num_columns(3)
                .spacing([6.0, 4.0])
                .show(ui, |ui| {
                    for part in Part::ALL {
                        ui.label(i18n::part(part));
                        let slot = look.slot(part);
                        let mut style = slot.style;
                        egui::ComboBox::from_id_salt(("style", part))
                            .width(96.0)
                            .selected_text(i18n::style(part, style))
                            .show_ui(ui, |ui| {
                                for s in 0..STYLE_COUNT {
                                    ui.selectable_value(&mut style, s, i18n::style(part, s));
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
        if ui.button(t("randomize")).clicked() {
            look = CharacterLook::random(ws.random_seed());
        }
        if ui.button(t("library_open")).clicked() {
            ws.library_draft = None;
            ws.library_edit = None;
            ws.library_open = true;
        }
        if ui.button(t("save_to_library")).clicked() {
            let motions = ws.scene.motions(id).unwrap_or_default();
            ws.save_character_with(&t("character"), look, motions);
        }
        if ui.button(t("remove_character")).clicked() {
            remove = true;
        }
    });
    if remove {
        ws.scene.set_character(id, None);
    } else if ws.scene.character(id) != Some(look) {
        ws.scene.set_character(id, Some(look));
    }
}
