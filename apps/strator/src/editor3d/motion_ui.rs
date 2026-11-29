use bevy_egui::egui;
use strator_library::model::Bone;
use strator_library::motion::{self, Key, Motion, MotionRef, MotionSet, Slot};

use super::Workspace3d;
use crate::editor::library;
use crate::i18n::{self, t, tf};
use crate::preview3d::{ModelPreview, PreviewSlot};
use crate::workspace::{MotionEdit, SceneDoc};

const MAX_ANGLE: f32 = 180.0;
const MAX_LIFT: f32 = 0.6;
const MAX_DURATION: f32 = 10.0;
const KEY_GRAB: f32 = 8.0;
const TRACK_PAD: f32 = 10.0;
const HOLD_AT_END: f32 = 0.5;

pub fn movements_section(ui: &mut egui::Ui, ws: &mut Workspace3d) {
    library::subsection_title(ui, &t("movements"), |ui| {
        ui.menu_button("+", |ui| new_motion_menu(ui, ws))
            .response
            .on_hover_text(t("create_a_movement"));
    });
    if ws.motions.motions.is_empty() {
        ui.weak(t("no_movements_yet"));
    }
    let current = ws.motion_edit.as_ref().map(|e| e.id);
    let mut picked = None;
    for saved in &ws.motions.motions {
        if ui
            .selectable_label(current == Some(saved.id), &saved.motion.name)
            .on_hover_text(t("edit_in_the_movement_editor"))
            .clicked()
        {
            picked = Some(saved.id);
        }
    }
    if let Some(id) = picked {
        ws.motion_edit = Some(MotionEdit::new(id));
    }
}

fn new_motion_menu(ui: &mut egui::Ui, ws: &mut Workspace3d) {
    if ui.button(t("blank_movement")).clicked() {
        ws.create_motion(Motion {
            name: t("movement"),
            duration: 1.0,
            looping: true,
            keys: vec![Key::new(0.0), Key::new(0.5)],
        });
        ui.close();
    }
    ui.menu_button(t("copy_of_a_built_in"), |ui| {
        for (id, builtin) in motion::builtins() {
            if ui.button(i18n::builtin_motion(id)).clicked() {
                let mut copy = builtin.clone();
                copy.name = i18n::builtin_motion(id);
                ws.create_motion(copy);
                ui.close();
            }
        }
    });
}

pub fn target_slots(ui: &mut egui::Ui, ws: &mut Workspace3d) {
    let Some(mut set) = ws.target_motions() else {
        return;
    };
    ui.separator();
    if slot_grid(ui, ws, &mut set, "library_slots", true) {
        ws.set_target_motions(set);
    }
}

pub fn entity_slots(ui: &mut egui::Ui, ws: &mut Workspace3d) {
    let Some(id) = ws.selected else { return };
    let Some(mut set) = ws.scene.motions(id) else {
        return;
    };
    ui.add_space(4.0);
    if slot_grid(ui, ws, &mut set, "entity_slots", false) {
        ws.scene.set_motions(id, set);
    }
}

fn choices(ws: &Workspace3d) -> Vec<(MotionRef, String)> {
    let mut list: Vec<(MotionRef, String)> = motion::builtins()
        .map(|(id, _)| (MotionRef::Builtin(id.into()), i18n::builtin_motion(id)))
        .collect();
    list.extend(
        ws.motions
            .motions
            .iter()
            .map(|m| (MotionRef::Project(m.id), m.motion.name.clone())),
    );
    list
}

fn slot_grid(
    ui: &mut egui::Ui,
    ws: &mut Workspace3d,
    set: &mut MotionSet,
    salt: &str,
    previews: bool,
) -> bool {
    let before = set.clone();
    library::subsection_title(ui, &t("movements"), |ui| {
        if ui
            .small_button("+")
            .on_hover_text(t("add_a_custom_movement"))
            .clicked()
        {
            let base = t("custom_movement");
            let name = (1..)
                .map(|n| format!("{base} {n}"))
                .find(|name| !set.custom.contains_key(name))
                .unwrap_or(base);
            set.custom.insert(name, MotionRef::Builtin("wave".into()));
        }
    });
    let choices = choices(ws);
    let before_preview = ws.previewed_motion().cloned();
    let mut preview = previews.then(|| before_preview.clone()).flatten();
    let mut edit = None;
    let mut renamed = None;
    let mut removed = None;
    egui::Grid::new(salt)
        .num_columns(3)
        .spacing([6.0, 4.0])
        .show(ui, |ui| {
            for slot in Slot::ALL {
                ui.label(i18n::slot(slot));
                let mut current = set.get(slot);
                picker(ui, (salt, slot.id()), &mut current, &choices);
                if current != set.get(slot) {
                    if current == MotionRef::Builtin(slot.id().into()) {
                        set.slots.remove(&slot);
                    } else {
                        set.slots.insert(slot, current.clone());
                    }
                }
                ui.horizontal(|ui| row_buttons(ui, &current, previews, &mut preview, &mut edit));
                ui.end_row();
            }
            for (name, current) in set.custom.iter_mut() {
                let mut text = name.clone();
                let response = ui.add(egui::TextEdit::singleline(&mut text).desired_width(80.0));
                if response.lost_focus() && text.trim() != name && !text.trim().is_empty() {
                    renamed = Some((name.clone(), text.trim().to_string()));
                }
                picker(ui, (salt, name.as_str()), current, &choices);
                ui.horizontal(|ui| {
                    row_buttons(ui, current, previews, &mut preview, &mut edit);
                    if ui
                        .small_button("x")
                        .on_hover_text(t("remove_custom_movement"))
                        .clicked()
                    {
                        removed = Some(name.clone());
                    }
                });
                ui.end_row();
            }
        });
    if let Some((from, to)) = renamed
        && !set.custom.contains_key(&to)
        && let Some(motion) = set.custom.remove(&from)
    {
        set.custom.insert(to, motion);
    }
    if let Some(name) = removed {
        set.custom.remove(&name);
    }
    if previews
        && preview != before_preview
        && let Some(target) = ws.look_target()
    {
        ws.preview_motion = preview.map(|motion| (target, motion));
    }
    if let Some(id) = edit {
        ws.motion_edit = Some(MotionEdit::new(id));
    }
    *set != before
}

fn picker(
    ui: &mut egui::Ui,
    salt: impl std::hash::Hash + std::fmt::Debug,
    current: &mut MotionRef,
    choices: &[(MotionRef, String)],
) {
    let selected = choices
        .iter()
        .find(|(motion, _)| motion == current)
        .map_or_else(|| t("missing_movement"), |(_, name)| name.clone());
    egui::ComboBox::from_id_salt(salt)
        .width(110.0)
        .selected_text(selected)
        .show_ui(ui, |ui| {
            let mut builtins = true;
            for (motion, name) in choices {
                if builtins && matches!(motion, MotionRef::Project(_)) {
                    builtins = false;
                    ui.separator();
                }
                ui.selectable_value(current, motion.clone(), name);
            }
        });
}

fn row_buttons(
    ui: &mut egui::Ui,
    motion: &MotionRef,
    previews: bool,
    preview: &mut Option<MotionRef>,
    edit: &mut Option<u64>,
) {
    if previews {
        preview_button(ui, motion, preview);
    }
    if let MotionRef::Project(id) = motion
        && ui
            .small_button("✏")
            .on_hover_text(t("edit_in_the_movement_editor"))
            .clicked()
    {
        *edit = Some(*id);
    }
}

fn preview_button(ui: &mut egui::Ui, motion: &MotionRef, preview: &mut Option<MotionRef>) {
    let playing = preview.as_ref() == Some(motion);
    let label = if playing { "■" } else { "▶" };
    let hint = if playing {
        t("stop_preview")
    } else {
        t("preview_movement")
    };
    if ui.small_button(label).on_hover_text(hint).clicked() {
        *preview = if playing { None } else { Some(motion.clone()) };
    }
}

#[derive(Default)]
struct Actions {
    duplicate: bool,
    export: bool,
    delete: bool,
}

pub fn editor_window(ctx: &egui::Context, ws: &mut Workspace3d, preview: &ModelPreview) {
    let Some(mut edit) = ws.motion_edit.take() else {
        return;
    };
    let look = ws
        .target_look()
        .or_else(|| ws.selected_look())
        .unwrap_or_default();
    let texture = preview.show(PreviewSlot::Motion, &look);
    let aspect = preview.aspect();
    let dt = ctx.input(|i| i.stable_dt).min(0.1);
    let mut clipboard = ws.key_clipboard.take();
    let Some(motion) = ws.motions.get_mut(edit.id) else {
        ws.key_clipboard = clipboard;
        return;
    };
    let mut open = true;
    let mut actions = Actions::default();
    egui::Window::new(t("movement_editor"))
        .id(egui::Id::new("movement_editor"))
        .open(&mut open)
        .default_width(640.0)
        .resizable(true)
        .show(ctx, |ui| {
            header(ui, motion, &mut actions);
            ui.separator();
            ui.horizontal_top(|ui| {
                let size = egui::vec2(260.0 * aspect, 260.0);
                match texture {
                    Some(id) => {
                        let response = ui
                            .add(
                                egui::Image::new(egui::load::SizedTexture::new(id, size))
                                    .sense(egui::Sense::drag()),
                            )
                            .on_hover_text(t("drag_to_turn"));
                        if response.dragged() {
                            edit.yaw += response.drag_delta().x * 0.012;
                        }
                    }
                    None => {
                        ui.allocate_space(size);
                    }
                }
                ui.add_space(8.0);
                pose_editor(ui, motion, &mut edit);
            });
            ui.separator();
            timeline(ui, motion, &mut edit, &mut clipboard, dt);
        });
    ws.key_clipboard = clipboard;
    let id = edit.id;
    if actions.duplicate {
        let mut copy = motion.clone();
        copy.name = tf("copy_of", &[("name", &copy.name)]);
        ws.create_motion(copy);
        return;
    }
    if actions.delete {
        ws.delete_motion(id);
        return;
    }
    if open {
        ws.motion_edit = Some(edit);
    }
    if actions.export {
        ws.export_motion(id);
    }
}

fn header(ui: &mut egui::Ui, motion: &mut Motion, actions: &mut Actions) {
    ui.horizontal_wrapped(|ui| {
        ui.label(t("name"));
        ui.add(egui::TextEdit::singleline(&mut motion.name).desired_width(150.0));
        ui.label(t("length"));
        if ui
            .add(
                egui::DragValue::new(&mut motion.duration)
                    .range(Motion::MIN_DURATION..=MAX_DURATION)
                    .speed(0.01)
                    .max_decimals(2)
                    .suffix(" s"),
            )
            .changed()
        {
            let duration = motion.duration();
            for key in &mut motion.keys {
                key.time = key.time.min(duration);
            }
        }
        ui.checkbox(&mut motion.looping, t("loop"))
            .on_hover_text(t("loop_hint"));
    });
    ui.horizontal_wrapped(|ui| {
        actions.duplicate = ui.button(t("duplicate")).clicked();
        actions.export = ui
            .button(t("export"))
            .on_hover_text(t("export_hint"))
            .clicked();
        actions.delete = ui.button(t("delete")).clicked();
    });
}

fn pose_editor(ui: &mut egui::Ui, motion: &mut Motion, edit: &mut MotionEdit) {
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            ui.set_width(130.0);
            ui.strong(t("body_parts"));
            for bone in Bone::ALL {
                let indent = depth(bone) as f32 * 8.0;
                ui.horizontal(|ui| {
                    ui.add_space(indent);
                    ui.selectable_value(&mut edit.bone, bone, i18n::bone(bone));
                });
            }
        });
        ui.add_space(8.0);
        ui.vertical(|ui| {
            let Some(index) = edit.key.filter(|k| *k < motion.keys.len()) else {
                ui.weak(t("select_a_key_hint"));
                return;
            };
            let key = &mut motion.keys[index];
            ui.strong(tf("key_at", &[("time", &format!("{:.2}", key.time))]));
            ui.label(i18n::bone(edit.bone));
            let mut angles = key.angles(edit.bone);
            let mut lift = key.lift;
            egui::Grid::new("angles")
                .num_columns(2)
                .spacing([6.0, 4.0])
                .show(ui, |ui| {
                    for (axis, label) in [t("bend"), t("twist"), t("tilt")].iter().enumerate() {
                        ui.label(label);
                        ui.add(
                            egui::Slider::new(&mut angles[axis], -MAX_ANGLE..=MAX_ANGLE)
                                .suffix("°")
                                .max_decimals(0),
                        );
                        ui.end_row();
                    }
                    if edit.bone == Bone::Hips {
                        ui.label(t("height"));
                        ui.add(
                            egui::Slider::new(&mut lift, -MAX_LIFT..=MAX_LIFT)
                                .suffix(" m")
                                .max_decimals(2),
                        );
                        ui.end_row();
                    }
                });
            if angles != key.angles(edit.bone) {
                key.set(edit.bone, angles);
            }
            key.lift = lift;
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                if ui.button(t("reset_part")).clicked() {
                    key.set(edit.bone, [0.0; 3]);
                    if edit.bone == Bone::Hips {
                        key.lift = 0.0;
                    }
                }
                let other = edit.bone.mirror();
                if ui
                    .add_enabled(
                        other != edit.bone,
                        egui::Button::new(t("copy_to_other_side")),
                    )
                    .on_hover_text(t("copy_to_other_side_hint"))
                    .clicked()
                {
                    key.set(other, mirror_angles(angles));
                }
                if ui
                    .button(t("mirror_pose"))
                    .on_hover_text(t("mirror_pose_hint"))
                    .clicked()
                {
                    let source = key.clone();
                    key.bones.clear();
                    for (bone, angles) in &source.bones {
                        key.set(bone.mirror(), mirror_angles(*angles));
                    }
                }
                if ui.button(t("reset_pose")).clicked() {
                    key.bones.clear();
                    key.lift = 0.0;
                }
            });
        });
    });
}

fn depth(bone: Bone) -> usize {
    std::iter::successors(bone.parent(), |b| b.parent()).count()
}

fn mirror_angles(angles: [f32; 3]) -> [f32; 3] {
    [angles[0], -angles[1], -angles[2]]
}

fn sort_keys(motion: &mut Motion, selected: Option<usize>) -> Option<usize> {
    let mut order: Vec<usize> = (0..motion.keys.len()).collect();
    order.sort_by(|a, b| motion.keys[*a].time.total_cmp(&motion.keys[*b].time));
    motion.keys = order.iter().map(|i| motion.keys[*i].clone()).collect();
    selected.and_then(|s| order.iter().position(|i| *i == s))
}

fn timeline(
    ui: &mut egui::Ui,
    motion: &mut Motion,
    edit: &mut MotionEdit,
    clipboard: &mut Option<Key>,
    dt: f32,
) {
    let duration = motion.duration();
    if edit.playing {
        edit.key = None;
        edit.time += dt;
        if motion.looping {
            edit.time = edit.time.rem_euclid(duration);
        } else if edit.time > duration + HOLD_AT_END {
            edit.time = 0.0;
        }
    } else if let Some(key) = edit.key.and_then(|k| motion.keys.get(k)) {
        edit.time = key.time;
    }
    ui.horizontal_wrapped(|ui| {
        let label = if edit.playing { t("pause") } else { t("play") };
        if ui.button(label).clicked() {
            edit.playing = !edit.playing;
        }
        ui.monospace(format!(
            "{:.2} / {:.2} s",
            edit.time.min(duration),
            duration
        ));
        ui.separator();
        if ui
            .button(t("add_key"))
            .on_hover_text(t("add_key_hint"))
            .clicked()
        {
            let time = edit.time.clamp(0.0, duration);
            edit.playing = false;
            match motion
                .keys
                .iter()
                .position(|k| (k.time - time).abs() < 0.005)
            {
                Some(index) => edit.key = Some(index),
                None => {
                    let pose = motion.sample(time);
                    motion.keys.push(Key::from_pose(time, &pose));
                    edit.key = sort_keys(motion, Some(motion.keys.len() - 1));
                }
            }
        }
        if ui
            .add_enabled(
                edit.key.is_some() && motion.keys.len() > 1,
                egui::Button::new(t("delete_key")),
            )
            .clicked()
            && let Some(index) = edit.key.take()
        {
            motion.keys.remove(index);
        }
        if ui
            .add_enabled(edit.key.is_some(), egui::Button::new(t("copy_key")))
            .on_hover_text(t("copy_key_hint"))
            .clicked()
            && let Some(key) = edit.key.and_then(|k| motion.keys.get(k))
        {
            *clipboard = Some(key.clone());
        }
        if ui
            .add_enabled(clipboard.is_some(), egui::Button::new(t("paste_key")))
            .on_hover_text(t("paste_key_hint"))
            .clicked()
            && let Some(copied) = clipboard.as_ref()
        {
            edit.playing = false;
            match edit.key.and_then(|k| motion.keys.get_mut(k)) {
                Some(key) => {
                    key.lift = copied.lift;
                    key.bones = copied.bones.clone();
                }
                None => {
                    let time = edit.time.clamp(0.0, duration);
                    let mut key = copied.clone();
                    key.time = time;
                    match motion
                        .keys
                        .iter()
                        .position(|k| (k.time - time).abs() < 0.005)
                    {
                        Some(index) => {
                            motion.keys[index] = key;
                            edit.key = Some(index);
                        }
                        None => {
                            motion.keys.push(key);
                            edit.key = sort_keys(motion, Some(motion.keys.len() - 1));
                        }
                    }
                }
            }
        }
        if let Some(index) = edit.key
            && let Some(key) = motion.keys.get_mut(index)
        {
            ui.label(t("key_time"));
            if ui
                .add(
                    egui::DragValue::new(&mut key.time)
                        .range(0.0..=duration)
                        .speed(0.005)
                        .max_decimals(2)
                        .suffix(" s"),
                )
                .changed()
            {
                edit.key = sort_keys(motion, Some(index));
            }
        }
    });
    track(ui, motion, edit, duration);
}

fn track(ui: &mut egui::Ui, motion: &mut Motion, edit: &mut MotionEdit, duration: f32) {
    let width = ui.available_width().max(120.0);
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(width, 36.0), egui::Sense::click_and_drag());
    let left = rect.left() + TRACK_PAD;
    let span = (rect.width() - TRACK_PAD * 2.0).max(1.0);
    let x_of = |time: f32| left + time / duration * span;
    let time_of = |x: f32| ((x - left) / span * duration).clamp(0.0, duration);
    let visuals = ui.visuals().clone();
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 4.0, visuals.extreme_bg_color);
    let mid = rect.center().y;
    let steps = (duration * 10.0).round() as usize;
    for step in 0..=steps {
        let time = step as f32 * 0.1;
        let major = step % 5 == 0;
        let half = if major { 9.0 } else { 4.0 };
        painter.line_segment(
            [
                egui::pos2(x_of(time), mid - half),
                egui::pos2(x_of(time), mid + half),
            ],
            egui::Stroke::new(1.0, visuals.weak_text_color().gamma_multiply(0.6)),
        );
    }
    let grab_id = response.id.with("grab");
    let pointer = response.interact_pointer_pos();
    if response.drag_started() || response.clicked() {
        let hit = pointer.and_then(|pos| {
            motion
                .keys
                .iter()
                .enumerate()
                .map(|(i, k)| (i, (x_of(k.time) - pos.x).abs()))
                .filter(|(_, d)| *d <= KEY_GRAB)
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(i, _)| i)
        });
        edit.playing = false;
        match hit {
            Some(index) => edit.key = Some(index),
            None => {
                edit.key = None;
                if let Some(pos) = pointer {
                    edit.time = time_of(pos.x);
                }
            }
        }
        ui.data_mut(|d| d.insert_temp(grab_id, hit.is_some()));
    }
    if response.dragged()
        && let Some(pos) = pointer
    {
        let grabbing = ui.data(|d| d.get_temp::<bool>(grab_id)).unwrap_or(false);
        match edit.key {
            Some(index) if grabbing => {
                if let Some(key) = motion.keys.get_mut(index) {
                    key.time = time_of(pos.x);
                }
                edit.key = sort_keys(motion, Some(index));
            }
            _ => {
                edit.key = None;
                edit.time = time_of(pos.x);
            }
        }
    }
    for (index, key) in motion.keys.iter().enumerate() {
        let center = egui::pos2(x_of(key.time), mid);
        let r = 6.0;
        let points = vec![
            center + egui::vec2(0.0, -r),
            center + egui::vec2(r, 0.0),
            center + egui::vec2(0.0, r),
            center + egui::vec2(-r, 0.0),
        ];
        let selected = edit.key == Some(index);
        let fill = if selected {
            visuals.selection.bg_fill
        } else {
            visuals.text_color()
        };
        painter.add(egui::Shape::convex_polygon(
            points,
            fill,
            egui::Stroke::new(1.0, visuals.extreme_bg_color),
        ));
    }
    let x = x_of(edit.time.min(duration));
    painter.line_segment(
        [egui::pos2(x, rect.top()), egui::pos2(x, rect.bottom())],
        egui::Stroke::new(2.0, egui::Color32::from_rgb(240, 110, 90)),
    );
    response.on_hover_text(t("timeline_hint"));
}
