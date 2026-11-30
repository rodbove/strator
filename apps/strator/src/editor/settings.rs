use bevy_egui::egui;
use strator_project::{
    Align, GameKey, MAX_TEXT_SCALE, MIN_TEXT_SCALE, PlayerOptions, Quality, RESOLUTIONS,
};

use super::startup::text_field;
use crate::i18n::t;
use crate::workspace::{SceneDoc, Workspace};

#[derive(Clone, Default)]
struct NewLanguage {
    code: String,
    name: String,
}

pub fn inspector<S: SceneDoc>(ui: &mut egui::Ui, ws: &mut Workspace<S>, language: Option<&str>) {
    let mut removed = None;
    {
        let settings = &mut ws.startup.settings;
        ui.label(t("settings_screen"));
        ui.weak(t("settings_screen_hint"));
        ui.separator();

        egui::CollapsingHeader::new(t("settings_shown"))
            .default_open(true)
            .show(ui, |ui| {
                let shown = &mut settings.shown;
                ui.checkbox(&mut shown.resolution, t("game_resolution"));
                ui.checkbox(&mut shown.fullscreen, t("game_fullscreen"));
                ui.checkbox(&mut shown.vsync, t("game_vsync"));
                ui.checkbox(&mut shown.graphics, t("game_graphics"))
                    .on_hover_text(t("game_graphics_hint"));
                ui.checkbox(&mut shown.text_scale, t("game_text_size"));
                ui.checkbox(&mut shown.master_volume, t("game_master_volume"));
                ui.checkbox(&mut shown.music_volume, t("game_music_volume"));
                ui.checkbox(&mut shown.effects_volume, t("game_effects_volume"));
                ui.weak(t("volume_note"));
                ui.checkbox(&mut shown.language, t("game_language"))
                    .on_hover_text(t("game_language_hint"));
            });

        egui::CollapsingHeader::new(t("settings_defaults"))
            .default_open(false)
            .show(ui, |ui| {
                defaults(ui, &mut settings.defaults, &settings.languages)
            });

        egui::CollapsingHeader::new(t("settings_style"))
            .default_open(false)
            .show(ui, |ui| {
                let style = &mut settings.style;
                egui::Grid::new("settings_style")
                    .num_columns(2)
                    .spacing([8.0, 4.0])
                    .show(ui, |ui| {
                        ui.label(t("title"));
                        text_field(
                            ui,
                            &mut style.title,
                            &mut style.title_translations,
                            language,
                            false,
                        );
                        ui.end_row();
                        for (label, color) in [
                            (t("backdrop_color"), &mut style.backdrop),
                            (t("panel_color"), &mut style.panel),
                            (t("text_color"), &mut style.text),
                            (t("accent_color"), &mut style.accent),
                        ] {
                            ui.label(label);
                            ui.color_edit_button_srgb(color);
                            ui.end_row();
                        }
                        ui.label(t("text_size"));
                        ui.add(
                            egui::DragValue::new(&mut style.text_size)
                                .range(10.0..=48.0)
                                .speed(0.2),
                        );
                        ui.end_row();
                        ui.label(t("panel_position"));
                        ui.horizontal(|ui| {
                            ui.selectable_value(&mut style.align, Align::Left, t("align_left"));
                            ui.selectable_value(&mut style.align, Align::Center, t("align_center"));
                            ui.selectable_value(&mut style.align, Align::Right, t("align_right"));
                        });
                        ui.end_row();
                    });
            });

        egui::CollapsingHeader::new(t("settings_in_game"))
            .default_open(true)
            .show(ui, |ui| {
                let in_game = &mut settings.in_game;
                ui.checkbox(&mut in_game.enabled, t("settings_in_game_enabled"));
                ui.add_enabled_ui(in_game.enabled, |ui| {
                    ui.label(t("settings_in_game_keys"));
                    ui.horizontal_wrapped(|ui| {
                        for key in GameKey::ALL {
                            let mut on = in_game.keys.contains(&key);
                            if ui.checkbox(&mut on, key.label()).changed() {
                                if on {
                                    in_game.keys.push(key);
                                    in_game.keys.sort();
                                } else {
                                    in_game.keys.retain(|k| *k != key);
                                }
                            }
                        }
                    });
                });
                ui.weak(t("settings_in_game_hint"));
            });

        egui::CollapsingHeader::new(t("game_languages"))
            .default_open(true)
            .show(ui, |ui| {
                ui.weak(t("game_languages_hint"));
                egui::Grid::new("game_languages")
                    .num_columns(3)
                    .spacing([6.0, 4.0])
                    .show(ui, |ui| {
                        for (index, lang) in settings.languages.iter_mut().enumerate() {
                            ui.add(egui::TextEdit::singleline(&mut lang.name).desired_width(110.0));
                            ui.monospace(&lang.code);
                            if index == 0 {
                                ui.weak(t("primary_language"))
                                    .on_hover_text(t("primary_language_hint"));
                            } else if ui
                                .small_button("x")
                                .on_hover_text(t("remove_language"))
                                .clicked()
                            {
                                removed = Some(lang.code.clone());
                            }
                            ui.end_row();
                        }
                    });
                let id = egui::Id::new("new_game_language");
                let mut draft: NewLanguage = ui.data(|d| d.get_temp(id)).unwrap_or_default();
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut draft.name)
                            .hint_text(t("language_name"))
                            .desired_width(110.0),
                    );
                    ui.add(
                        egui::TextEdit::singleline(&mut draft.code)
                            .hint_text(t("language_code"))
                            .desired_width(60.0),
                    );
                    if ui.button(t("add_language")).clicked()
                        && settings.add_language(&draft.code, &draft.name)
                    {
                        draft = NewLanguage::default();
                    }
                });
                ui.data_mut(|d| d.insert_temp(id, draft));
            });
    }
    if let Some(code) = removed {
        ws.startup.forget_language(&code);
        ws.fix_startup_edit();
    }
}

fn defaults(
    ui: &mut egui::Ui,
    player: &mut PlayerOptions,
    languages: &[strator_project::GameLanguage],
) {
    egui::Grid::new("settings_defaults")
        .num_columns(2)
        .spacing([8.0, 4.0])
        .show(ui, |ui| {
            ui.label(t("game_resolution"));
            let [w, h] = player.resolution;
            egui::ComboBox::from_id_salt("default_resolution")
                .selected_text(format!("{w} × {h}"))
                .show_ui(ui, |ui| {
                    for [cw, ch] in RESOLUTIONS {
                        ui.selectable_value(
                            &mut player.resolution,
                            [cw, ch],
                            format!("{cw} × {ch}"),
                        );
                    }
                });
            ui.end_row();
            ui.label(t("game_fullscreen"));
            ui.checkbox(&mut player.fullscreen, "");
            ui.end_row();
            ui.label(t("game_vsync"));
            ui.checkbox(&mut player.vsync, "");
            ui.end_row();
            ui.label(t("game_graphics"));
            ui.horizontal(|ui| {
                for (quality, label) in [
                    (Quality::Low, t("game_quality_low")),
                    (Quality::Medium, t("game_quality_medium")),
                    (Quality::High, t("game_quality_high")),
                ] {
                    ui.selectable_value(&mut player.graphics, quality, label);
                }
            });
            ui.end_row();
            ui.label(t("game_text_size"));
            let mut scale = player.text_scale * 100.0;
            if ui
                .add(
                    egui::Slider::new(&mut scale, MIN_TEXT_SCALE * 100.0..=MAX_TEXT_SCALE * 100.0)
                        .suffix("%")
                        .step_by(5.0),
                )
                .changed()
            {
                player.text_scale = scale / 100.0;
            }
            ui.end_row();
            for (label, value) in [
                (t("game_master_volume"), &mut player.master_volume),
                (t("game_music_volume"), &mut player.music_volume),
                (t("game_effects_volume"), &mut player.effects_volume),
            ] {
                ui.label(label);
                let mut shown = *value * 100.0;
                if ui
                    .add(egui::Slider::new(&mut shown, 0.0..=100.0).suffix("%"))
                    .changed()
                {
                    *value = shown / 100.0;
                }
                ui.end_row();
            }
            if languages.len() > 1 {
                ui.label(t("game_language"));
                let current = languages
                    .iter()
                    .find(|l| l.code == player.language)
                    .or(languages.first())
                    .map_or_else(String::new, |l| l.name.clone());
                egui::ComboBox::from_id_salt("default_language")
                    .selected_text(current)
                    .show_ui(ui, |ui| {
                        for lang in languages {
                            ui.selectable_value(
                                &mut player.language,
                                lang.code.clone(),
                                &lang.name,
                            );
                        }
                    });
                ui.end_row();
            }
        });
    player.clamp();
}
