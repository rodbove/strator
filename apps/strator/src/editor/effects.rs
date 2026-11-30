use bevy_egui::egui;
use strator_project::{
    AnimKey, Animation, ButtonLook, ButtonShape, Ease, EntranceKind, HoverEffect, LoopKind, Shadow,
    TextLook,
};

use crate::i18n::t;

const MAX_DEPTH: f32 = 40.0;
const MAX_TIME: f32 = 60.0;

fn ease_label(ease: Ease) -> String {
    match ease {
        Ease::Linear => t("ease_linear"),
        Ease::Smooth => t("ease_smooth"),
        Ease::Out => t("ease_out"),
        Ease::Back => t("ease_back"),
        Ease::Bounce => t("ease_bounce"),
    }
}

fn entrance_label(kind: EntranceKind) -> String {
    match kind {
        EntranceKind::None => t("effect_none"),
        EntranceKind::Fade => t("entrance_fade"),
        EntranceKind::SlideLeft => t("entrance_slide_left"),
        EntranceKind::SlideRight => t("entrance_slide_right"),
        EntranceKind::SlideUp => t("entrance_slide_up"),
        EntranceKind::SlideDown => t("entrance_slide_down"),
        EntranceKind::Pop => t("entrance_pop"),
        EntranceKind::Zoom => t("entrance_zoom"),
        EntranceKind::Drop => t("entrance_drop"),
        EntranceKind::Spin => t("entrance_spin"),
        EntranceKind::Typewriter => t("entrance_typewriter"),
    }
}

fn loop_label(kind: LoopKind) -> String {
    match kind {
        LoopKind::None => t("effect_none"),
        LoopKind::Pulse => t("loop_pulse"),
        LoopKind::Bob => t("loop_bob"),
        LoopKind::Sway => t("loop_sway"),
        LoopKind::Shake => t("loop_shake"),
        LoopKind::Blink => t("loop_blink"),
        LoopKind::Glow => t("loop_glow"),
        LoopKind::Spin => t("loop_spin"),
    }
}

fn shape_label(shape: ButtonShape) -> String {
    match shape {
        ButtonShape::Flat => t("shape_flat"),
        ButtonShape::Rounded => t("shape_rounded"),
        ButtonShape::Pill => t("shape_pill"),
        ButtonShape::Outline => t("shape_outline"),
        ButtonShape::Beveled => t("shape_beveled"),
    }
}

fn hover_label(hover: HoverEffect) -> String {
    match hover {
        HoverEffect::None => t("effect_none"),
        HoverEffect::Grow => t("hover_grow"),
        HoverEffect::Lift => t("hover_lift"),
        HoverEffect::Glow => t("hover_glow"),
    }
}

fn combo<T: Copy + PartialEq>(
    ui: &mut egui::Ui,
    id: impl std::hash::Hash + std::fmt::Debug,
    value: &mut T,
    options: &[T],
    label: fn(T) -> String,
) -> bool {
    let mut changed = false;
    egui::ComboBox::from_id_salt(id)
        .selected_text(label(*value))
        .show_ui(ui, |ui| {
            for option in options {
                changed |= ui
                    .selectable_value(value, *option, label(*option))
                    .changed();
            }
        });
    changed
}

fn seconds(ui: &mut egui::Ui, value: &mut f32) {
    ui.add(
        egui::DragValue::new(value)
            .range(0.0..=MAX_TIME)
            .speed(0.02)
            .max_decimals(2)
            .suffix(" s"),
    );
}

fn optional_color(ui: &mut egui::Ui, value: &mut Option<[u8; 3]>, fallback: [u8; 3]) {
    ui.horizontal(|ui| {
        let mut on = value.is_some();
        if ui.checkbox(&mut on, "").changed() {
            *value = on.then_some(fallback);
        }
        if let Some(color) = value {
            ui.color_edit_button_srgb(color);
        } else {
            ui.weak(t("automatic"));
        }
    });
}

fn shadow_rows(ui: &mut egui::Ui, shadow: &mut Shadow) {
    ui.label(t("shadow"));
    ui.checkbox(&mut shadow.enabled, "");
    ui.end_row();
    if !shadow.enabled {
        return;
    }
    ui.label(t("shadow_offset"));
    ui.horizontal(|ui| {
        ui.add(
            egui::DragValue::new(&mut shadow.offset[0])
                .prefix("x ")
                .speed(0.5),
        );
        ui.add(
            egui::DragValue::new(&mut shadow.offset[1])
                .prefix("y ")
                .speed(0.5),
        );
    });
    ui.end_row();
    ui.label(t("shadow_softness"));
    ui.add(egui::Slider::new(&mut shadow.softness, 0.0..=40.0));
    ui.end_row();
    ui.label(t("shadow_color"));
    ui.color_edit_button_srgb(&mut shadow.color);
    ui.end_row();
    ui.label(t("opacity"));
    ui.add(egui::Slider::new(&mut shadow.opacity, 0.0..=1.0).max_decimals(2));
    ui.end_row();
}

fn text_rows(ui: &mut egui::Ui, look: &mut TextLook) {
    ui.label(t("depth_3d")).on_hover_text(t("depth_3d_hint"));
    ui.add(egui::Slider::new(&mut look.depth, 0.0..=MAX_DEPTH).max_decimals(0));
    ui.end_row();
    if look.depth > 0.0 {
        ui.label(t("depth_direction"));
        ui.add(
            egui::Slider::new(&mut look.depth_angle, 0.0..=360.0)
                .suffix("°")
                .max_decimals(0),
        );
        ui.end_row();
        ui.label(t("depth_color"));
        ui.color_edit_button_srgb(&mut look.depth_color);
        ui.end_row();
        ui.label(t("highlight")).on_hover_text(t("highlight_hint"));
        ui.checkbox(&mut look.highlight, "");
        ui.end_row();
    }
    ui.label(t("outline"));
    ui.horizontal(|ui| {
        ui.add(egui::Slider::new(&mut look.outline, 0.0..=12.0).max_decimals(1));
        if look.outline > 0.0 {
            ui.color_edit_button_srgb(&mut look.outline_color);
        }
    });
    ui.end_row();
    ui.label(t("glow"));
    ui.horizontal(|ui| {
        ui.add(egui::Slider::new(&mut look.glow, 0.0..=30.0).max_decimals(0));
        ui.color_edit_button_srgb(&mut look.glow_color)
            .on_hover_text(t("glow_color_hint"));
    });
    ui.end_row();
    shadow_rows(ui, &mut look.shadow);
}

pub fn text_look(ui: &mut egui::Ui, look: &mut TextLook) {
    egui::CollapsingHeader::new(t("look"))
        .id_salt("text_look")
        .show(ui, |ui| {
            egui::Grid::new("text_look_grid")
                .num_columns(2)
                .spacing([8.0, 4.0])
                .show(ui, |ui| text_rows(ui, look));
            if !look.is_plain() && ui.small_button(t("reset_look")).clicked() {
                *look = TextLook::default();
            }
        });
}

pub fn button_look(ui: &mut egui::Ui, look: &mut ButtonLook, fill: [u8; 3], assets: &[String]) {
    egui::CollapsingHeader::new(t("look"))
        .id_salt("button_look")
        .show(ui, |ui| {
            egui::Grid::new("button_look_grid")
                .num_columns(2)
                .spacing([8.0, 4.0])
                .show(ui, |ui| {
                    ui.label(t("shape"));
                    combo(
                        ui,
                        "button_shape",
                        &mut look.shape,
                        &ButtonShape::ALL,
                        shape_label,
                    );
                    ui.end_row();
                    if matches!(
                        look.shape,
                        ButtonShape::Rounded | ButtonShape::Outline | ButtonShape::Beveled
                    ) {
                        ui.label(t("corner_radius"));
                        ui.add(egui::Slider::new(&mut look.radius, 0.0..=60.0).max_decimals(0));
                        ui.end_row();
                    }
                    if look.shape == ButtonShape::Beveled {
                        ui.label(t("bevel_depth"));
                        ui.add(egui::Slider::new(&mut look.bevel, 0.0..=24.0).max_decimals(0));
                        ui.end_row();
                    }
                    ui.label(t("border"));
                    ui.horizontal(|ui| {
                        ui.add(egui::Slider::new(&mut look.border, 0.0..=12.0).max_decimals(1));
                        if look.border > 0.0 {
                            ui.color_edit_button_srgb(&mut look.border_color);
                        }
                    });
                    ui.end_row();
                    ui.label(t("gradient")).on_hover_text(t("gradient_hint"));
                    optional_color(ui, &mut look.gradient, strator_project::darker(fill, 0.3));
                    ui.end_row();
                    shadow_rows(ui, &mut look.shadow);
                    ui.label(t("background_image"))
                        .on_hover_text(t("background_image_hint"));
                    let shown = look.image.clone().unwrap_or_else(|| t("effect_none"));
                    egui::ComboBox::from_id_salt("button_image")
                        .selected_text(shown)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut look.image, None, t("effect_none"));
                            for name in assets {
                                ui.selectable_value(&mut look.image, Some(name.clone()), name);
                            }
                        });
                    ui.end_row();
                    if look.image.is_some() {
                        ui.label(t("image_corner"))
                            .on_hover_text(t("image_corner_hint"));
                        ui.add(egui::Slider::new(&mut look.slice, 0.0..=128.0).max_decimals(0));
                        ui.end_row();
                    }
                });
            ui.separator();
            ui.strong(t("hover_and_press"));
            egui::Grid::new("button_hover_grid")
                .num_columns(2)
                .spacing([8.0, 4.0])
                .show(ui, |ui| {
                    ui.label(t("hover_effect"));
                    combo(
                        ui,
                        "button_hover",
                        &mut look.hover,
                        &HoverEffect::ALL,
                        hover_label,
                    );
                    ui.end_row();
                    ui.label(t("hover_color"));
                    optional_color(
                        ui,
                        &mut look.hover_fill,
                        strator_project::lighter(fill, 0.2),
                    );
                    ui.end_row();
                    ui.label(t("hover_text_color"));
                    optional_color(ui, &mut look.hover_text, [255, 255, 255]);
                    ui.end_row();
                    ui.label(t("press_color"));
                    optional_color(
                        ui,
                        &mut look.press_fill,
                        strator_project::darker(fill, 0.15),
                    );
                    ui.end_row();
                });
            ui.separator();
            ui.strong(t("button_text_look"));
            egui::Grid::new("button_text_grid")
                .num_columns(2)
                .spacing([8.0, 4.0])
                .show(ui, |ui| text_rows(ui, &mut look.text));
            if !look.is_plain() && ui.small_button(t("reset_look")).clicked() {
                *look = ButtonLook::default();
            }
        });
}

pub fn animation(ui: &mut egui::Ui, animation: &mut Animation, preview: &mut Option<f32>) {
    egui::CollapsingHeader::new(t("animation"))
        .id_salt("item_animation")
        .show(ui, |ui| {
            ui.strong(t("entrance")).on_hover_text(t("entrance_hint"));
            egui::Grid::new("entrance_grid")
                .num_columns(2)
                .spacing([8.0, 4.0])
                .show(ui, |ui| {
                    let entrance = &mut animation.entrance;
                    ui.label(t("effect"));
                    combo(
                        ui,
                        "entrance_kind",
                        &mut entrance.kind,
                        &EntranceKind::ALL,
                        entrance_label,
                    );
                    ui.end_row();
                    if entrance.kind != EntranceKind::None {
                        ui.label(t("delay"));
                        seconds(ui, &mut entrance.delay);
                        ui.end_row();
                        ui.label(t("duration"));
                        seconds(ui, &mut entrance.duration);
                        ui.end_row();
                        ui.label(t("ease"));
                        combo(
                            ui,
                            "entrance_ease",
                            &mut entrance.ease,
                            &Ease::ALL,
                            ease_label,
                        );
                        ui.end_row();
                    }
                });
            ui.separator();
            ui.strong(t("loop_effect"))
                .on_hover_text(t("loop_effect_hint"));
            egui::Grid::new("loop_grid")
                .num_columns(2)
                .spacing([8.0, 4.0])
                .show(ui, |ui| {
                    let looping = &mut animation.looping;
                    ui.label(t("effect"));
                    let before = looping.kind;
                    if combo(
                        ui,
                        "loop_kind",
                        &mut looping.kind,
                        &LoopKind::ALL,
                        loop_label,
                    ) && looping.kind != before
                    {
                        looping.amount = looping.kind.default_amount();
                    }
                    ui.end_row();
                    if looping.kind != LoopKind::None {
                        ui.label(t("loop_period"));
                        ui.add(
                            egui::DragValue::new(&mut looping.period)
                                .range(0.05..=MAX_TIME)
                                .speed(0.02)
                                .max_decimals(2)
                                .suffix(" s"),
                        );
                        ui.end_row();
                        ui.label(t("loop_amount"))
                            .on_hover_text(t("loop_amount_hint"));
                        ui.add(egui::DragValue::new(&mut looping.amount).speed(0.02));
                        ui.end_row();
                    }
                });
            ui.separator();
            timeline(ui, animation, preview);
        });
}

fn timeline(ui: &mut egui::Ui, animation: &mut Animation, preview: &mut Option<f32>) {
    let timeline = &mut animation.timeline;
    ui.horizontal(|ui| {
        ui.strong(t("keyframes")).on_hover_text(t("keyframes_hint"));
        let now = preview.unwrap_or(0.0);
        if ui
            .small_button(t("add_key"))
            .on_hover_text(t("add_key_hint"))
            .clicked()
        {
            timeline.insert(now);
            *preview = Some(now);
        }
    });
    if timeline.keys.is_empty() {
        ui.weak(t("no_keys"));
        return;
    }
    ui.checkbox(&mut timeline.repeat, t("repeat_keys"));
    let mut removed = None;
    let mut seek = None;
    for (index, key) in timeline.keys.iter_mut().enumerate() {
        let current = preview.is_some_and(|p| (p - key.time).abs() < 0.005);
        let title = format!("{} {} · {:.2} s", t("key"), index + 1, key.time);
        egui::CollapsingHeader::new(egui::RichText::new(title).strong().color(if current {
            ui.visuals().selection.stroke.color
        } else {
            ui.visuals().text_color()
        }))
        .id_salt(("anim_key", index))
        .show(ui, |ui| {
            key_editor(ui, key, index, &mut removed, &mut seek);
        });
    }
    if let Some(time) = seek {
        *preview = Some(time);
    }
    if let Some(index) = removed {
        timeline.keys.remove(index);
    }
    timeline.sort();
}

fn key_editor(
    ui: &mut egui::Ui,
    key: &mut AnimKey,
    index: usize,
    removed: &mut Option<usize>,
    seek: &mut Option<f32>,
) {
    egui::Grid::new(("anim_key_grid", index))
        .num_columns(2)
        .spacing([8.0, 4.0])
        .show(ui, |ui| {
            ui.label(t("time"));
            seconds(ui, &mut key.time);
            ui.end_row();
            ui.label(t("move"));
            ui.horizontal(|ui| {
                ui.add(
                    egui::DragValue::new(&mut key.offset[0])
                        .prefix("x ")
                        .speed(1.0),
                );
                ui.add(
                    egui::DragValue::new(&mut key.offset[1])
                        .prefix("y ")
                        .speed(1.0),
                );
            });
            ui.end_row();
            ui.label(t("scale"));
            ui.add(
                egui::DragValue::new(&mut key.scale)
                    .range(0.0..=10.0)
                    .speed(0.01)
                    .max_decimals(2),
            );
            ui.end_row();
            ui.label(t("rotation"));
            ui.add(
                egui::DragValue::new(&mut key.rotation)
                    .speed(1.0)
                    .suffix("°"),
            );
            ui.end_row();
            ui.label(t("opacity"));
            ui.add(egui::Slider::new(&mut key.opacity, 0.0..=1.0).max_decimals(2));
            ui.end_row();
            ui.label(t("ease")).on_hover_text(t("key_ease_hint"));
            combo(
                ui,
                ("key_ease", index),
                &mut key.ease,
                &Ease::ALL,
                ease_label,
            );
            ui.end_row();
        });
    ui.horizontal(|ui| {
        if ui.small_button(t("go_to_key")).clicked() {
            *seek = Some(key.time);
        }
        if ui.small_button(t("remove_key")).clicked() {
            *removed = Some(index);
        }
    });
}
