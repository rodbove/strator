use bevy_egui::egui;
use strator_project::{
    Align, ButtonAction, CANVAS_HEIGHT, CANVAS_WIDTH, Item, ItemKind, MIN_ITEM_SIZE, Screen, Skip,
    Translations,
};

use crate::i18n::t;
use crate::startup_view::{self, Layout, Textures};
use crate::workspace::{ItemDrag, SceneDoc, ScreenRef, StartupEdit, Workspace};

const HANDLE: f32 = 10.0;
const SNAP: f32 = 10.0;
const CENTER_SNAP: f32 = 8.0;
const MAX_DURATION: f32 = 30.0;
const MAX_TEXT: f32 = 200.0;

#[derive(Default)]
pub struct StartupRequests {
    pub import: bool,
}

pub fn toggle<S: SceneDoc>(ui: &mut egui::Ui, ws: &mut Workspace<S>) {
    let open = ws.startup_edit.is_some();
    if ui
        .selectable_label(open, t("startup_screens"))
        .on_hover_text(t("startup_screens_hint"))
        .clicked()
    {
        ws.startup_edit = if open {
            None
        } else {
            Some(StartupEdit {
                screen: ScreenRef::Strator,
                item: None,
                drag: None,
                language: None,
                preview: None,
                playing: false,
            })
        };
    }
}

pub fn play_options<S: SceneDoc>(ui: &mut egui::Ui, ws: &mut Workspace<S>) {
    ui.menu_button("⚙", |ui| {
        ui.strong(t("play_test_options"));
        ui.checkbox(&mut ws.startup.play_test.splashes, t("show_splash_screens"));
        ui.add_enabled(
            ws.startup.menu.is_some(),
            egui::Checkbox::new(&mut ws.startup.play_test.menu, t("show_menu_screen")),
        );
    })
    .response
    .on_hover_text(t("play_test_options"));
}

fn item_label(item: &Item) -> String {
    let short = |text: &str| {
        let line = text.lines().next().unwrap_or_default();
        if line.chars().count() > 18 {
            format!("{}…", line.chars().take(18).collect::<String>())
        } else {
            line.to_string()
        }
    };
    match &item.kind {
        ItemKind::Text { text, .. } => format!("{}: {}", t("text"), short(text)),
        ItemKind::Image { asset } => format!("{}: {}", t("image"), short(asset)),
        ItemKind::Button { text, .. } => format!("{}: {}", t("button"), short(text)),
    }
}

pub fn view<S: SceneDoc>(
    ui: &mut egui::Ui,
    ws: &mut Workspace<S>,
    textures: &Textures,
    requests: &mut StartupRequests,
) {
    let Some(mut edit) = ws.startup_edit.clone() else {
        return;
    };
    let rect = ui.max_rect();
    ui.painter()
        .rect_filled(rect, 0.0, ui.visuals().extreme_bg_color);
    ui.add_space(6.0);
    ui.horizontal_wrapped(|ui| {
        ui.add_space(6.0);
        if ui
            .selectable_label(edit.screen == ScreenRef::Strator, t("made_with_strator"))
            .on_hover_text(t("strator_screen_hint"))
            .clicked()
        {
            edit.screen = ScreenRef::Strator;
            edit.item = None;
        }
        for (index, splash) in ws.startup.splashes.iter().enumerate() {
            if ui
                .selectable_label(edit.screen == ScreenRef::Splash(index), &splash.name)
                .clicked()
            {
                edit.screen = ScreenRef::Splash(index);
                edit.item = None;
            }
        }
        if ui
            .small_button(t("add_splash"))
            .on_hover_text(t("add_splash_hint"))
            .clicked()
        {
            let number = ws.startup.splashes.len() + 1;
            ws.startup.splashes.push(Screen::splash(
                &format!("{} {number}", t("splash")),
                &t("your_text_here"),
            ));
            edit.screen = ScreenRef::Splash(ws.startup.splashes.len() - 1);
            edit.item = None;
        }
        ui.separator();
        match ws.startup.menu {
            Some(_) => {
                if ui
                    .selectable_label(edit.screen == ScreenRef::Menu, t("menu_screen"))
                    .clicked()
                {
                    edit.screen = ScreenRef::Menu;
                    edit.item = None;
                }
            }
            None => {
                if ui
                    .small_button(t("add_menu"))
                    .on_hover_text(t("add_menu_hint"))
                    .clicked()
                {
                    ws.startup.menu = Some(Screen::menu_with_settings(
                        &t("menu_screen"),
                        ws.project.name(),
                        &t("start"),
                        &t("settings"),
                        &t("quit"),
                    ));
                    edit.screen = ScreenRef::Menu;
                    edit.item = None;
                }
            }
        }
        for (target, slot, label, hint) in [
            (
                ScreenRef::Win,
                ws.startup.win.is_some(),
                t("win_screen"),
                t("win_screen_hint"),
            ),
            (
                ScreenRef::Lose,
                ws.startup.lose.is_some(),
                t("lose_screen"),
                t("lose_screen_hint"),
            ),
        ] {
            if slot {
                if ui.selectable_label(edit.screen == target, &label).clicked() {
                    edit.screen = target;
                    edit.item = None;
                }
            } else if ui
                .small_button(format!("+ {label}"))
                .on_hover_text(hint)
                .clicked()
            {
                let title = if target == ScreenRef::Win {
                    t("you_win")
                } else {
                    t("you_lose")
                };
                let screen = Screen::end(
                    &label,
                    &title,
                    &t("play_again"),
                    &t("main_menu"),
                    &t("quit"),
                );
                if target == ScreenRef::Win {
                    ws.startup.win = Some(screen);
                } else {
                    ws.startup.lose = Some(screen);
                }
                edit.screen = target;
                edit.item = None;
            }
        }
        if ui
            .selectable_label(edit.screen == ScreenRef::Settings, t("settings_screen"))
            .on_hover_text(t("settings_screen_hint"))
            .clicked()
        {
            edit.screen = ScreenRef::Settings;
            edit.item = None;
        }
        let languages = &ws.startup.settings.languages;
        if languages.len() > 1 {
            ui.separator();
            ui.add(egui::Label::new(t("text_language")).wrap_mode(egui::TextWrapMode::Extend));
            let shown = edit
                .language
                .as_ref()
                .and_then(|code| languages.iter().find(|l| l.code == *code))
                .or(languages.first())
                .map_or_else(String::new, |l| l.name.clone());
            egui::ComboBox::from_id_salt("text_language")
                .selected_text(shown)
                .show_ui(ui, |ui| {
                    for (index, lang) in languages.iter().enumerate() {
                        let code = (index > 0).then(|| lang.code.clone());
                        ui.selectable_value(&mut edit.language, code, &lang.name);
                    }
                })
                .response
                .on_hover_text(t("text_language_hint"));
        }
    });
    ui.horizontal_wrapped(|ui| {
        ui.add_space(6.0);
        if edit.screen == ScreenRef::Strator {
            ui.weak(t("strator_screen_hint"));
            return;
        }
        if edit.screen == ScreenRef::Settings {
            ui.weak(t("settings_screen_hint"));
            return;
        }
        let assets = ws.assets.clone();
        let Some(screen) = ws.screen_mut(edit.screen) else {
            return;
        };
        if ui.button(t("add_text")).clicked() {
            edit.item = Some(screen.add(
                [440.0, 310.0, 400.0, 100.0],
                ItemKind::text(&t("your_text_here"), 48.0),
            ));
        }
        ui.menu_button(t("add_image"), |ui| {
            if ui.button(t("import_image")).clicked() {
                requests.import = true;
                ui.close();
            }
            if !assets.is_empty() {
                ui.separator();
            }
            for asset in &assets {
                if ui.button(asset).clicked() {
                    edit.item = Some(screen.add(
                        image_rect(textures, asset),
                        ItemKind::Image {
                            asset: asset.clone(),
                        },
                    ));
                    ui.close();
                }
            }
        });
        if edit.screen.has_buttons() && ui.button(t("add_button")).clicked() {
            edit.item = Some(screen.add(
                [480.0, 600.0, 320.0, 72.0],
                ItemKind::button(&t("start"), ButtonAction::Start),
            ));
        }
    });
    if let Some(screen) = ws.screen(edit.screen) {
        let length = match edit.screen {
            ScreenRef::Menu | ScreenRef::Win | ScreenRef::Lose => {
                screen.animation_length().max(1.0)
            }
            _ => screen.duration.max(0.1),
        };
        preview_bar(ui, &mut edit, length);
    }
    let area = ui.available_rect_before_wrap().shrink(12.0);
    let layout = Layout::fit(area);
    canvas(ui, ws, &mut edit, &layout, textures);
    ws.startup_edit = Some(edit);
}

fn preview_bar(ui: &mut egui::Ui, edit: &mut StartupEdit, length: f32) {
    if edit.playing {
        let dt = ui.input(|i| i.stable_dt).min(0.1);
        let time = edit.preview.unwrap_or(0.0) + dt;
        edit.preview = Some(if time > length { 0.0 } else { time });
        ui.ctx().request_repaint();
    }
    ui.horizontal(|ui| {
        ui.add_space(6.0);
        let icon = if edit.playing { "⏸" } else { "▶" };
        let hint = if edit.playing {
            t("pause_preview")
        } else {
            t("play_preview")
        };
        if ui.button(icon).on_hover_text(hint).clicked() {
            edit.playing = !edit.playing;
            if edit.playing && edit.preview.is_none_or(|p| p >= length) {
                edit.preview = Some(0.0);
            }
        }
        if ui
            .add_enabled(edit.preview.is_some(), egui::Button::new("⏹"))
            .on_hover_text(t("stop_preview"))
            .clicked()
        {
            edit.playing = false;
            edit.preview = None;
        }
        let mut time = edit.preview.unwrap_or(length);
        let slider = egui::Slider::new(&mut time, 0.0..=length)
            .suffix(" s")
            .max_decimals(2)
            .trailing_fill(true);
        if ui
            .add(slider)
            .on_hover_text(t("preview_time_hint"))
            .changed()
        {
            edit.preview = Some(time);
            edit.playing = false;
        }
        if edit.preview.is_none() {
            ui.weak(t("preview_rest"));
        }
    });
}

fn image_rect(textures: &Textures, asset: &str) -> [f32; 4] {
    let size = textures
        .get(asset)
        .map_or(bevy::math::Vec2::splat(256.0), |(_, size)| *size);
    let fit = (CANVAS_WIDTH * 0.6 / size.x.max(1.0))
        .min(CANVAS_HEIGHT * 0.6 / size.y.max(1.0))
        .min(1.0);
    let (w, h) = (size.x * fit, size.y * fit);
    [
        (CANVAS_WIDTH - w) * 0.5,
        (CANVAS_HEIGHT - h) * 0.5,
        w.max(MIN_ITEM_SIZE),
        h.max(MIN_ITEM_SIZE),
    ]
}

fn snap(value: f32, on: bool) -> f32 {
    if on {
        (value / SNAP).round() * SNAP
    } else {
        value
    }
}

fn handle_rect(layout: &Layout, item: &Item) -> egui::Rect {
    let rect = layout.rect(item.rect);
    egui::Rect::from_center_size(rect.right_bottom(), egui::vec2(HANDLE, HANDLE))
}

fn canvas<S: SceneDoc>(
    ui: &mut egui::Ui,
    ws: &mut Workspace<S>,
    edit: &mut StartupEdit,
    layout: &Layout,
    textures: &Textures,
) {
    let response = ui.interact(
        layout.canvas,
        ui.id().with("startup_canvas"),
        egui::Sense::click_and_drag(),
    );
    let painter = ui.painter_at(layout.canvas);
    let snapping = ws.snap && !ui.input(|i| i.modifiers.shift);
    if edit.screen == ScreenRef::Settings {
        painter.rect_filled(
            layout.canvas,
            0.0,
            startup_view::rgb(ws.startup.settings.style.backdrop),
        );
        let settings = &ws.startup.settings;
        let mut player = settings.defaults.clone();
        if let Some(code) = &edit.language {
            player.language = code.clone();
        }
        let full =
            egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(CANVAS_WIDTH, CANVAS_HEIGHT));
        let layer = egui::LayerId::new(ui.layer_id().order, ui.id().with("settings_preview"));
        ui.ctx().set_transform_layer(
            layer,
            egui::emath::TSTransform::new(layout.canvas.min.to_vec2(), layout.scale),
        );
        let mut child = egui::Ui::new(
            ui.ctx().clone(),
            ui.id().with("settings_preview_ui"),
            egui::UiBuilder::new().layer_id(layer).max_rect(full),
        );
        child.set_clip_rect(full);
        child.style_mut().visuals.disabled_alpha = 1.0;
        child.disable();
        crate::options::panel(
            &mut child,
            full,
            settings,
            &mut player,
            1.0,
            &[crate::options::PanelButton::Back],
        );
        ui.painter().rect_stroke(
            layout.canvas,
            0.0,
            egui::Stroke::new(1.0, ui.visuals().weak_text_color()),
            egui::StrokeKind::Outside,
        );
        return;
    }
    let language = edit.language.clone();
    let Some(screen) = ws.screen_mut(edit.screen) else {
        startup_view::paint_strator(&painter, layout);
        ui.painter().rect_stroke(
            layout.canvas,
            0.0,
            egui::Stroke::new(1.0, ui.visuals().weak_text_color()),
            egui::StrokeKind::Outside,
        );
        return;
    };
    let pointer = response.interact_pointer_pos();
    if response.drag_started() || response.clicked() {
        edit.drag = None;
        let on_handle = pointer
            .zip(edit.item.and_then(|id| screen.get(id)))
            .and_then(|(pos, item)| {
                handle_rect(layout, item)
                    .expand(3.0)
                    .contains(pos)
                    .then_some(item.id)
            });
        let hit = pointer.and_then(|pos| {
            screen
                .items
                .iter()
                .rev()
                .find(|i| layout.rect(i.rect).contains(pos))
                .map(|i| i.id)
        });
        match (on_handle, hit) {
            (Some(id), _) => edit.drag = Some(ItemDrag::Resize { id }),
            (None, Some(id)) => {
                edit.item = Some(id);
                if let (Some(pos), Some(item)) = (pointer, screen.get(id)) {
                    let at = layout.canvas_point(pos);
                    edit.drag = Some(ItemDrag::Move {
                        id,
                        grab: [at.x - item.rect[0], at.y - item.rect[1]],
                    });
                }
            }
            (None, None) => edit.item = None,
        }
        if response.clicked() {
            edit.drag = None;
        }
    }
    let mut guide = false;
    if response.dragged()
        && let Some(pos) = pointer
    {
        let at = layout.canvas_point(pos);
        match edit.drag {
            Some(ItemDrag::Move { id, grab }) => {
                if let Some(item) = screen.get_mut(id) {
                    let w = item.rect[2];
                    let mut x = snap(at.x - grab[0], snapping);
                    let y = snap(at.y - grab[1], snapping);
                    if (x + w * 0.5 - CANVAS_WIDTH * 0.5).abs() < CENTER_SNAP {
                        x = (CANVAS_WIDTH - w) * 0.5;
                        guide = true;
                    }
                    item.rect[0] = x;
                    item.rect[1] = y;
                    item.clamp();
                }
            }
            Some(ItemDrag::Resize { id }) => {
                if let Some(item) = screen.get_mut(id) {
                    item.rect[2] = snap(at.x - item.rect[0], snapping);
                    item.rect[3] = snap(at.y - item.rect[1], snapping);
                    item.clamp();
                }
            }
            None => {}
        }
    }
    if response.drag_stopped() {
        edit.drag = None;
    }
    let hover: std::collections::HashMap<u64, f32> = ui
        .ctx()
        .pointer_hover_pos()
        .filter(|_| edit.preview.is_some() && edit.drag.is_none())
        .and_then(|pos| {
            screen
                .buttons()
                .filter(|b| startup_view::item_area(layout, b, edit.preview).contains(pos))
                .last()
                .map(|b| (b.id, 1.0))
        })
        .into_iter()
        .collect();
    let frame = startup_view::Frame {
        time: edit.preview,
        hover: Some(&hover),
        pressed: None,
        language: language.as_deref(),
    };
    startup_view::paint(&painter, layout, screen, textures, &frame);
    if guide {
        let x = layout.canvas.center().x;
        painter.line_segment(
            [
                egui::pos2(x, layout.canvas.top()),
                egui::pos2(x, layout.canvas.bottom()),
            ],
            egui::Stroke::new(1.0, egui::Color32::from_rgb(240, 110, 90)),
        );
    }
    let accent = ui.visuals().selection.stroke.color;
    if let Some(item) = edit.item.and_then(|id| screen.get(id)) {
        painter.rect_stroke(
            layout.rect(item.rect),
            0.0,
            egui::Stroke::new(1.5, accent),
            egui::StrokeKind::Outside,
        );
        painter.rect_filled(handle_rect(layout, item), 2.0, accent);
    }
    ui.painter().rect_stroke(
        layout.canvas,
        0.0,
        egui::Stroke::new(1.0, ui.visuals().weak_text_color()),
        egui::StrokeKind::Outside,
    );
}

pub fn shortcuts<S: SceneDoc>(ctx: &egui::Context, ws: &mut Workspace<S>) {
    let Some(edit) = ws.startup_edit.clone() else {
        return;
    };
    if ctx.egui_wants_keyboard_input() {
        return;
    }
    let (delete, escape, duplicate, nudge) = ctx.input(|i| {
        let step = if i.modifiers.shift { 1.0 } else { SNAP };
        let mut nudge = [0.0f32; 2];
        if i.key_pressed(egui::Key::ArrowLeft) {
            nudge[0] -= step;
        }
        if i.key_pressed(egui::Key::ArrowRight) {
            nudge[0] += step;
        }
        if i.key_pressed(egui::Key::ArrowUp) {
            nudge[1] -= step;
        }
        if i.key_pressed(egui::Key::ArrowDown) {
            nudge[1] += step;
        }
        (
            i.key_pressed(egui::Key::Delete) || i.key_pressed(egui::Key::Backspace),
            i.key_pressed(egui::Key::Escape),
            i.modifiers.command && i.key_pressed(egui::Key::D),
            nudge,
        )
    });
    let Some(id) = edit.item else { return };
    let Some(screen) = ws.screen_mut(edit.screen) else {
        return;
    };
    let mut item = Some(id);
    if delete {
        screen.remove(id);
        item = None;
    } else if duplicate {
        item = screen.duplicate(id).or(item);
    } else if let Some(found) = screen.get_mut(id)
        && nudge != [0.0, 0.0]
    {
        found.rect[0] += nudge[0];
        found.rect[1] += nudge[1];
        found.clamp();
    }
    if escape {
        item = None;
    }
    if let Some(edit) = &mut ws.startup_edit {
        edit.item = item;
    }
}

pub fn inspector<S: SceneDoc>(ui: &mut egui::Ui, ws: &mut Workspace<S>) {
    let Some(mut edit) = ws.startup_edit.clone() else {
        return;
    };
    ui.strong(t("startup_screens"));
    if edit.screen == ScreenRef::Strator {
        ui.label(t("made_with_strator"));
        ui.weak(t("strator_screen_hint"));
        return;
    }
    if edit.screen == ScreenRef::Settings {
        crate::editor::settings::inspector(ui, ws, edit.language.as_deref());
        return;
    }
    let language = edit.language.clone();
    let scenes = ws.scenes.clone();
    let assets = ws.assets.clone();
    let splash_count = ws.startup.splashes.len();
    let mut screen_action = None;
    let Some(screen) = ws.screen_mut(edit.screen) else {
        return;
    };
    egui::Grid::new("startup_screen")
        .num_columns(2)
        .spacing([8.0, 4.0])
        .show(ui, |ui| {
            ui.label(t("name"));
            ui.text_edit_singleline(&mut screen.name);
            ui.end_row();
            ui.label(t("background"));
            ui.color_edit_button_srgb(&mut screen.background);
            ui.end_row();
            if !edit.screen.has_buttons() {
                ui.label(t("duration"));
                ui.add(
                    egui::DragValue::new(&mut screen.duration)
                        .range(0.5..=MAX_DURATION)
                        .speed(0.05)
                        .max_decimals(1)
                        .suffix(" s"),
                );
                ui.end_row();
            }
            ui.label(t("fade"));
            ui.add(
                egui::DragValue::new(&mut screen.fade)
                    .range(0.0..=3.0)
                    .speed(0.02)
                    .max_decimals(2)
                    .suffix(" s"),
            );
            ui.end_row();
            if !edit.screen.has_buttons() {
                ui.label(t("skip"));
                skip_editor(ui, &mut screen.skip, screen.duration);
                ui.end_row();
            }
        });
    ui.horizontal_wrapped(|ui| {
        if let ScreenRef::Splash(index) = edit.screen {
            if ui
                .add_enabled(index > 0, egui::Button::new(t("show_earlier")))
                .clicked()
            {
                screen_action = Some(ScreenAction::Move(index, index - 1));
            }
            if ui
                .add_enabled(index + 1 < splash_count, egui::Button::new(t("show_later")))
                .clicked()
            {
                screen_action = Some(ScreenAction::Move(index, index + 1));
            }
            if ui.button(t("duplicate")).clicked() {
                screen_action = Some(ScreenAction::Duplicate(index));
            }
        }
        if ui.button(t("delete_screen")).clicked() {
            screen_action = Some(ScreenAction::Delete);
        }
    });
    ui.separator();
    ui.strong(t("items"));
    ui.weak(t("startup_canvas_hint"));
    if screen.items.is_empty() {
        ui.weak(t("no_items_yet"));
    }
    for item in screen.items.iter().rev() {
        if ui
            .selectable_label(edit.item == Some(item.id), item_label(item))
            .clicked()
        {
            edit.item = Some(item.id);
        }
    }
    let mut item_action = None;
    if let Some(item) = edit.item.and_then(|id| screen.get_mut(id)) {
        ui.separator();
        item_editor(ui, item, &scenes, &assets, language.as_deref());
        match &mut item.kind {
            ItemKind::Text { look, .. } => super::effects::text_look(ui, look),
            ItemKind::Button { look, fill, .. } => {
                super::effects::button_look(ui, look, *fill, &assets)
            }
            ItemKind::Image { .. } => {}
        }
        super::effects::animation(ui, &mut item.animation, &mut edit.preview);
        ui.horizontal_wrapped(|ui| {
            if ui.button(t("bring_forward")).clicked() {
                item_action = Some(ItemAction::Order(1));
            }
            if ui.button(t("send_backward")).clicked() {
                item_action = Some(ItemAction::Order(-1));
            }
            if ui.button(t("duplicate")).on_hover_text("Ctrl+D").clicked() {
                item_action = Some(ItemAction::Duplicate);
            }
            if ui.button(t("delete")).on_hover_text("Delete").clicked() {
                item_action = Some(ItemAction::Delete);
            }
        });
    }
    if let Some(id) = edit.item {
        match item_action {
            Some(ItemAction::Order(step)) => screen.reorder(id, step),
            Some(ItemAction::Duplicate) => edit.item = screen.duplicate(id).or(edit.item),
            Some(ItemAction::Delete) => {
                screen.remove(id);
                edit.item = None;
            }
            None => {}
        }
    }
    match screen_action {
        Some(ScreenAction::Move(from, to)) => {
            ws.startup.splashes.swap(from, to);
            edit.screen = ScreenRef::Splash(to);
        }
        Some(ScreenAction::Duplicate(index)) => {
            let mut copy = ws.startup.splashes[index].clone();
            copy.name = crate::i18n::tf("copy_of", &[("name", &copy.name)]);
            ws.startup.splashes.insert(index + 1, copy);
            edit.screen = ScreenRef::Splash(index + 1);
            edit.item = None;
        }
        Some(ScreenAction::Delete) => {
            match edit.screen {
                ScreenRef::Splash(index) => {
                    ws.startup.splashes.remove(index);
                }
                ScreenRef::Menu => ws.startup.menu = None,
                ScreenRef::Win => ws.startup.win = None,
                ScreenRef::Lose => ws.startup.lose = None,
                ScreenRef::Strator | ScreenRef::Settings => {}
            }
            edit.item = None;
        }
        None => {}
    }
    ws.startup_edit = Some(edit);
    ws.fix_startup_edit();
}

enum ScreenAction {
    Move(usize, usize),
    Duplicate(usize),
    Delete,
}

enum ItemAction {
    Order(isize),
    Duplicate,
    Delete,
}

fn skip_editor(ui: &mut egui::Ui, skip: &mut Skip, duration: f32) {
    ui.horizontal(|ui| {
        let label = |skip: &Skip| match skip {
            Skip::Any => t("skip_any"),
            Skip::After(_) => t("skip_after"),
            Skip::Never => t("skip_never"),
        };
        egui::ComboBox::from_id_salt("skip_rule")
            .selected_text(label(skip))
            .show_ui(ui, |ui| {
                let after = match skip {
                    Skip::After(seconds) => *seconds,
                    _ => (duration * 0.5).min(1.0),
                };
                for option in [Skip::Any, Skip::After(after), Skip::Never] {
                    let selected = std::mem::discriminant(skip) == std::mem::discriminant(&option);
                    if ui.selectable_label(selected, label(&option)).clicked() {
                        *skip = option;
                    }
                }
            });
        if let Skip::After(seconds) = skip {
            ui.add(
                egui::DragValue::new(seconds)
                    .range(0.0..=MAX_DURATION)
                    .speed(0.05)
                    .max_decimals(1)
                    .suffix(" s"),
            );
        }
    });
}

pub fn text_field(
    ui: &mut egui::Ui,
    text: &mut String,
    translations: &mut Translations,
    language: Option<&str>,
    multiline: bool,
) {
    let add = |ui: &mut egui::Ui, value: &mut String, hint: &str| {
        let edit = if multiline {
            egui::TextEdit::multiline(value).desired_rows(2)
        } else {
            egui::TextEdit::singleline(value)
        };
        ui.add(edit.hint_text(hint)).changed()
    };
    match language {
        None => {
            add(ui, text, "");
        }
        Some(code) => {
            let mut value = translations.get(code).cloned().unwrap_or_default();
            if add(ui, &mut value, text) {
                if value.trim().is_empty() {
                    translations.remove(code);
                } else {
                    translations.insert(code.to_string(), value);
                }
            }
        }
    }
}

fn item_editor(
    ui: &mut egui::Ui,
    item: &mut Item,
    scenes: &[String],
    assets: &[String],
    language: Option<&str>,
) {
    egui::Grid::new("startup_item")
        .num_columns(2)
        .spacing([8.0, 4.0])
        .show(ui, |ui| {
            match &mut item.kind {
                ItemKind::Text {
                    text,
                    translations,
                    size,
                    color,
                    align,
                    ..
                } => {
                    ui.label(t("text"));
                    text_field(ui, text, translations, language, true);
                    ui.end_row();
                    ui.label(t("text_size"));
                    ui.add(egui::DragValue::new(size).range(6.0..=MAX_TEXT).speed(0.5));
                    ui.end_row();
                    ui.label(t("color"));
                    ui.color_edit_button_srgb(color);
                    ui.end_row();
                    ui.label(t("align"));
                    ui.horizontal(|ui| {
                        ui.selectable_value(align, Align::Left, t("align_left"));
                        ui.selectable_value(align, Align::Center, t("align_center"));
                        ui.selectable_value(align, Align::Right, t("align_right"));
                    });
                    ui.end_row();
                }
                ItemKind::Image { asset } => {
                    ui.label(t("image"));
                    egui::ComboBox::from_id_salt("startup_image")
                        .selected_text(asset.as_str())
                        .show_ui(ui, |ui| {
                            for name in assets {
                                ui.selectable_value(asset, name.clone(), name);
                            }
                        });
                    ui.end_row();
                }
                ItemKind::Button {
                    text,
                    translations,
                    size,
                    color,
                    fill,
                    action,
                    ..
                } => {
                    ui.label(t("text"));
                    text_field(ui, text, translations, language, false);
                    ui.end_row();
                    ui.label(t("text_size"));
                    ui.add(egui::DragValue::new(size).range(6.0..=MAX_TEXT).speed(0.5));
                    ui.end_row();
                    ui.label(t("text_color"));
                    ui.color_edit_button_srgb(color);
                    ui.end_row();
                    ui.label(t("button_color"));
                    ui.color_edit_button_srgb(fill);
                    ui.end_row();
                    ui.label(t("on_click"));
                    action_editor(ui, action, scenes);
                    ui.end_row();
                }
            }
            let [x, y, w, h] = &mut item.rect;
            ui.label(t("position"));
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(x).prefix("x ").speed(1.0));
                ui.add(egui::DragValue::new(y).prefix("y ").speed(1.0));
            });
            ui.end_row();
            ui.label(t("size"));
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(w).prefix("w ").speed(1.0));
                ui.add(egui::DragValue::new(h).prefix("h ").speed(1.0));
            });
            ui.end_row();
        });
    item.clamp();
}

fn action_editor(ui: &mut egui::Ui, action: &mut ButtonAction, scenes: &[String]) {
    let label = |action: &ButtonAction| match action {
        ButtonAction::Start => t("action_start"),
        ButtonAction::Scene(name) => crate::i18n::tf("action_scene", &[("scene", name)]),
        ButtonAction::Settings => t("action_settings"),
        ButtonAction::Menu => t("action_menu"),
        ButtonAction::Quit => t("action_quit"),
    };
    egui::ComboBox::from_id_salt("startup_action")
        .selected_text(label(action))
        .show_ui(ui, |ui| {
            ui.selectable_value(action, ButtonAction::Start, label(&ButtonAction::Start))
                .on_hover_text(t("action_start_hint"));
            for scene in scenes {
                let option = ButtonAction::Scene(scene.clone());
                let text = label(&option);
                ui.selectable_value(action, option, text);
            }
            ui.selectable_value(
                action,
                ButtonAction::Settings,
                label(&ButtonAction::Settings),
            );
            ui.selectable_value(action, ButtonAction::Menu, label(&ButtonAction::Menu))
                .on_hover_text(t("action_menu_hint"));
            ui.selectable_value(action, ButtonAction::Quit, label(&ButtonAction::Quit))
                .on_hover_text(t("action_quit_hint"));
        });
}

pub fn import_images<S: SceneDoc>(ws: &mut Workspace<S>, cache: &mut crate::images::ImageCache) {
    let Some(files) = rfd::FileDialog::new()
        .add_filter(t("images"), &["png", "jpg", "jpeg"])
        .pick_files()
    else {
        return;
    };
    let before = ws.assets.clone();
    ws.import_assets(&files, cache);
    let added = ws.assets.iter().find(|a| !before.contains(a)).cloned();
    let Some(asset) = added else { return };
    let Some(edit) = ws.startup_edit.clone() else {
        return;
    };
    if let Some(screen) = ws.screen_mut(edit.screen) {
        let id = screen.add(
            image_rect(&Textures::new(), &asset),
            ItemKind::Image { asset },
        );
        if let Some(edit) = &mut ws.startup_edit {
            edit.item = Some(id);
        }
    }
}
