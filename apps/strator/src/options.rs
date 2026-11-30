use bevy::ecs::system::{NonSendMarker, SystemParam};
use bevy::light::DirectionalLightShadowMap;
use bevy::prelude::*;
use bevy::render::view::Msaa;
use bevy::window::{MonitorSelection, PresentMode, PrimaryWindow, WindowMode};
use bevy::winit::WINIT_WINDOWS;
use bevy_egui::{EguiContexts, EguiPrimaryContextPass, egui};
use strator_project::{
    Align, GameKey, GameSettings, MAX_TEXT_SCALE, MIN_TEXT_SCALE, PlayerOptions, Project, Quality,
    RESOLUTIONS, Screen,
};

use crate::AppState;
use crate::i18n::t_in;
use crate::view::ViewportCamera;

const EDITOR_SHADOW_MAP: usize = 2048;
const PANEL_WIDTH: f32 = 0.46;
const DIM: u8 = 150;

#[derive(Resource, Clone)]
pub struct GameRun {
    pub settings: GameSettings,
    pub menu: Option<Screen>,
    pub project: Project,
    pub assets: Vec<String>,
}

impl GameRun {
    pub fn language(&self, player: &PlayerOptions) -> Option<String> {
        self.settings.language_for(player)
    }
}

#[derive(Resource, Default)]
pub struct PlayerStore {
    defaults: Option<PlayerOptions>,
    pub current: PlayerOptions,
}

impl PlayerStore {
    pub fn start(&mut self, defaults: &PlayerOptions) {
        if self.defaults.as_ref() != Some(defaults) {
            self.defaults = Some(defaults.clone());
            self.current = defaults.clone();
        }
    }
}

#[derive(Resource, Default)]
pub struct Overlay {
    pub open: bool,
}

#[derive(Resource)]
struct EditorWindow {
    size: Vec2,
    mode: WindowMode,
    present: PresentMode,
}

#[derive(Resource, Default)]
struct Applied(Option<PlayerOptions>);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanelButton {
    Back,
    Resume,
    MainMenu,
    StopTest,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<PlayerStore>()
        .init_resource::<Applied>()
        .init_resource::<Overlay>()
        .add_systems(OnExit(AppState::Editor), remember_editor)
        .add_systems(OnEnter(AppState::Editor), restore_editor)
        .add_systems(Update, apply.run_if(in_game))
        .add_systems(
            Update,
            game_keys
                .run_if(in_state(AppState::Play))
                .run_if(resource_exists::<GameRun>),
        )
        .add_systems(
            EguiPrimaryContextPass,
            game_overlay
                .run_if(in_state(AppState::Play))
                .run_if(resource_exists::<GameRun>),
        )
        .add_systems(OnExit(AppState::Play), close_overlay);
}

fn in_game(state: Res<State<AppState>>) -> bool {
    matches!(state.get(), AppState::Intro | AppState::Play)
}

pub fn running(overlay: Option<Res<Overlay>>) -> bool {
    !overlay.is_some_and(|o| o.open)
}

fn key_code(key: GameKey) -> KeyCode {
    match key {
        GameKey::Escape => KeyCode::Escape,
        GameKey::Tab => KeyCode::Tab,
        GameKey::P => KeyCode::KeyP,
        GameKey::M => KeyCode::KeyM,
        GameKey::F1 => KeyCode::F1,
        GameKey::F10 => KeyCode::F10,
    }
}

fn request_size(window: Entity, width: f32, height: f32) {
    WINIT_WINDOWS.with_borrow(|windows| {
        if let Some(winit_window) = windows.get_window(window) {
            let _ = winit_window.request_inner_size(winit::dpi::LogicalSize::new(width, height));
        }
    });
}

fn close_overlay(mut overlay: ResMut<Overlay>) {
    overlay.open = false;
}

fn remember_editor(mut commands: Commands, window: Single<&Window, With<PrimaryWindow>>) {
    commands.insert_resource(EditorWindow {
        size: window.resolution.size(),
        mode: window.mode,
        present: window.present_mode,
    });
}

#[derive(SystemParam)]
struct Graphics<'w, 's> {
    commands: Commands<'w, 's>,
    cameras: Query<'w, 's, Entity, With<ViewportCamera>>,
    lights: Query<'w, 's, &'static mut DirectionalLight>,
    shadow_map: ResMut<'w, DirectionalLightShadowMap>,
}

impl Graphics<'_, '_> {
    fn set(&mut self, msaa: Msaa, shadows: bool, size: usize) {
        for camera in &self.cameras {
            self.commands.entity(camera).insert(msaa);
        }
        for mut light in &mut self.lights {
            light.shadow_maps_enabled = shadows;
        }
        self.shadow_map.size = size;
    }
}

fn restore_editor(
    saved: Option<Res<EditorWindow>>,
    mut applied: ResMut<Applied>,
    window: Single<(Entity, &mut Window), With<PrimaryWindow>>,
    _main_thread: NonSendMarker,
    mut graphics: Graphics,
) {
    let Some(saved) = saved else { return };
    let (entity, mut window) = window.into_inner();
    applied.0 = None;
    if window.mode != saved.mode {
        window.mode = saved.mode;
    }
    if window.resolution.size() != saved.size {
        request_size(entity, saved.size.x, saved.size.y);
    }
    if window.present_mode != saved.present {
        window.present_mode = saved.present;
    }
    graphics.set(Msaa::Sample4, true, EDITOR_SHADOW_MAP);
    graphics.commands.remove_resource::<EditorWindow>();
}

fn apply(
    store: Res<PlayerStore>,
    mut applied: ResMut<Applied>,
    window: Single<(Entity, &mut Window), With<PrimaryWindow>>,
    _main_thread: NonSendMarker,
    mut graphics: Graphics,
) {
    let player = &store.current;
    let before = applied.0.as_ref();
    if before == Some(player) {
        return;
    }
    let (entity, mut window) = window.into_inner();
    let changed = |f: fn(&PlayerOptions) -> bool| before.is_none_or(|b| f(b) != f(player));
    if changed(|p| p.fullscreen) {
        window.mode = if player.fullscreen {
            WindowMode::BorderlessFullscreen(MonitorSelection::Current)
        } else {
            WindowMode::Windowed
        };
    }
    let resized = before.is_none_or(|b| b.resolution != player.resolution || b.fullscreen);
    if resized && !player.fullscreen {
        let [w, h] = player.resolution;
        request_size(entity, w as f32, h as f32);
    }
    if changed(|p| p.vsync) {
        window.present_mode = if player.vsync {
            PresentMode::AutoVsync
        } else {
            PresentMode::AutoNoVsync
        };
    }
    if before.is_none_or(|b| b.graphics != player.graphics) {
        let (msaa, shadows, size) = match player.graphics {
            Quality::Low => (Msaa::Off, false, 1024),
            Quality::Medium => (Msaa::Sample4, true, 1024),
            Quality::High => (Msaa::Sample4, true, 4096),
        };
        graphics.set(msaa, shadows, size);
    }
    applied.0 = Some(player.clone());
}

fn game_keys(
    keys: Res<ButtonInput<KeyCode>>,
    run: Res<GameRun>,
    mut overlay: ResMut<Overlay>,
    mut next: ResMut<NextState<AppState>>,
) {
    if keys.just_pressed(KeyCode::F6) {
        next.set(AppState::Editor);
        return;
    }
    let toggles = GameKey::ALL
        .iter()
        .any(|key| run.settings.opens_with(*key) && keys.just_pressed(key_code(*key)));
    if toggles {
        overlay.open = !overlay.open;
    } else if keys.just_pressed(KeyCode::Escape) {
        if overlay.open {
            overlay.open = false;
        } else {
            next.set(AppState::Editor);
        }
    }
}

fn game_overlay(
    mut contexts: EguiContexts,
    run: Res<GameRun>,
    mut store: ResMut<PlayerStore>,
    mut overlay: ResMut<Overlay>,
    mut next: ResMut<NextState<AppState>>,
    mut commands: Commands,
) -> Result {
    if !overlay.open {
        return Ok(());
    }
    let ctx = contexts.ctx_mut()?;
    let area = ctx.viewport_rect();
    let layer = egui::LayerId::new(egui::Order::Foreground, egui::Id::new("game_overlay"));
    let mut ui = egui::Ui::new(
        ctx.clone(),
        "game_overlay".into(),
        egui::UiBuilder::new().layer_id(layer).max_rect(area),
    );
    ui.painter()
        .rect_filled(area, 0.0, egui::Color32::from_black_alpha(DIM));
    let mut buttons = vec![PanelButton::Resume];
    if run.menu.is_some() {
        buttons.push(PanelButton::MainMenu);
    }
    buttons.push(PanelButton::StopTest);
    let scale = (area.width() / strator_project::CANVAS_WIDTH)
        .min(area.height() / strator_project::CANVAS_HEIGHT);
    let pressed = panel(
        &mut ui,
        area,
        &run.settings,
        &mut store.current,
        scale,
        &buttons,
    );
    match pressed {
        Some(PanelButton::Resume | PanelButton::Back) => overlay.open = false,
        Some(PanelButton::MainMenu) => {
            overlay.open = false;
            if let Some(menu) = run.menu.clone() {
                crate::intro::menu_only(&mut commands, menu);
                next.set(AppState::Intro);
            }
        }
        Some(PanelButton::StopTest) => next.set(AppState::Editor),
        None => {}
    }
    Ok(())
}

fn rgb(color: [u8; 3]) -> egui::Color32 {
    egui::Color32::from_rgb(color[0], color[1], color[2])
}

fn button_label(button: PanelButton, language: &str) -> String {
    match button {
        PanelButton::Back => t_in(language, "game_back"),
        PanelButton::Resume => t_in(language, "game_resume"),
        PanelButton::MainMenu => t_in(language, "game_main_menu"),
        PanelButton::StopTest => t_in(language, "game_stop_test"),
    }
}

fn quality_label(quality: Quality, language: &str) -> String {
    match quality {
        Quality::Low => t_in(language, "game_quality_low"),
        Quality::Medium => t_in(language, "game_quality_medium"),
        Quality::High => t_in(language, "game_quality_high"),
    }
}

fn style_ui(ui: &mut egui::Ui, settings: &GameSettings, font: f32) {
    let style = &settings.style;
    let text = rgb(style.text);
    let accent = rgb(style.accent);
    let panel = rgb(style.panel);
    let ui_style = ui.style_mut();
    for (text_style, font_id) in ui_style.text_styles.iter_mut() {
        font_id.size = match text_style {
            egui::TextStyle::Heading => font * 1.6,
            egui::TextStyle::Small => font * 0.8,
            _ => font,
        };
    }
    ui_style.spacing.item_spacing = egui::vec2(font * 0.5, font * 0.45);
    ui_style.spacing.button_padding = egui::vec2(font * 0.6, font * 0.3);
    ui_style.spacing.interact_size.y = font * 1.4;
    ui_style.spacing.slider_width = font * 9.0;
    let visuals = &mut ui_style.visuals;
    visuals.override_text_color = Some(text);
    visuals.selection.bg_fill = accent;
    visuals.selection.stroke.color = text;
    visuals.extreme_bg_color = panel.gamma_multiply(0.7);
    for widget in [
        &mut visuals.widgets.inactive,
        &mut visuals.widgets.hovered,
        &mut visuals.widgets.active,
        &mut visuals.widgets.open,
    ] {
        widget.bg_fill = panel.gamma_multiply(1.4);
        widget.weak_bg_fill = panel.gamma_multiply(1.4);
        widget.fg_stroke.color = text;
    }
    visuals.widgets.hovered.weak_bg_fill = accent.gamma_multiply(0.8);
    visuals.widgets.active.weak_bg_fill = accent;
    visuals.window_fill = panel;
    visuals.panel_fill = panel;
}

fn percent_slider(ui: &mut egui::Ui, value: &mut f32) {
    let mut shown = (*value * 100.0).round();
    if ui
        .add(
            egui::Slider::new(&mut shown, 0.0..=100.0)
                .suffix("%")
                .max_decimals(0),
        )
        .changed()
    {
        *value = shown / 100.0;
    }
}

pub fn panel(
    ui: &mut egui::Ui,
    area: egui::Rect,
    settings: &GameSettings,
    player: &mut PlayerOptions,
    scale: f32,
    buttons: &[PanelButton],
) -> Option<PanelButton> {
    let language = settings
        .language_for(player)
        .unwrap_or_else(|| settings.primary_language().to_string());
    let font = (settings.style.text_size * player.text_scale * scale).max(6.0);
    let width = area.width() * PANEL_WIDTH;
    let x = match settings.style.align {
        Align::Left => area.left() + area.width() * 0.06,
        Align::Center => area.center().x - width * 0.5,
        Align::Right => area.right() - area.width() * 0.06 - width,
    };
    let top = area.top() + area.height() * 0.1;
    let rect =
        egui::Rect::from_min_size(egui::pos2(x, top), egui::vec2(width, area.height() * 0.8));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect));
    style_ui(&mut child, settings, font);
    let shown = settings.shown;
    let mut pressed = None;
    let title = settings
        .style
        .shown_title(settings.language_for(player).as_deref())
        .to_string();
    egui::Frame::new()
        .fill(rgb(settings.style.panel))
        .corner_radius(font * 0.6)
        .inner_margin(font * 1.2)
        .show(&mut child, |ui| {
            ui.set_width(width - font * 2.4);
            ui.vertical_centered(|ui| ui.heading(title));
            ui.add_space(font * 0.6);
            egui::Grid::new("game_settings")
                .num_columns(2)
                .spacing([font, font * 0.5])
                .show(ui, |ui| {
                    if shown.resolution {
                        ui.label(t_in(&language, "game_resolution"));
                        let [w, h] = player.resolution;
                        let mut choices: Vec<[u32; 2]> = RESOLUTIONS.to_vec();
                        if !choices.contains(&player.resolution) {
                            choices.insert(0, player.resolution);
                        }
                        ui.add_enabled_ui(!player.fullscreen, |ui| {
                            egui::ComboBox::from_id_salt("game_resolution")
                                .selected_text(format!("{w} × {h}"))
                                .show_ui(ui, |ui| {
                                    for [cw, ch] in choices {
                                        ui.selectable_value(
                                            &mut player.resolution,
                                            [cw, ch],
                                            format!("{cw} × {ch}"),
                                        );
                                    }
                                });
                        });
                        ui.end_row();
                    }
                    if shown.fullscreen {
                        ui.label(t_in(&language, "game_fullscreen"));
                        ui.checkbox(&mut player.fullscreen, "");
                        ui.end_row();
                    }
                    if shown.vsync {
                        ui.label(t_in(&language, "game_vsync"));
                        ui.checkbox(&mut player.vsync, "");
                        ui.end_row();
                    }
                    if shown.graphics {
                        ui.label(t_in(&language, "game_graphics"));
                        ui.horizontal(|ui| {
                            for quality in Quality::ALL {
                                ui.selectable_value(
                                    &mut player.graphics,
                                    quality,
                                    quality_label(quality, &language),
                                );
                            }
                        });
                        ui.end_row();
                    }
                    if shown.text_scale {
                        ui.label(t_in(&language, "game_text_size"));
                        let mut shown_scale = (player.text_scale * 100.0).round();
                        let range = MIN_TEXT_SCALE * 100.0..=MAX_TEXT_SCALE * 100.0;
                        let response = ui.add(
                            egui::Slider::new(&mut shown_scale, range)
                                .suffix("%")
                                .step_by(5.0)
                                .max_decimals(0),
                        );
                        if response.drag_stopped() || (response.changed() && !response.dragged()) {
                            player.text_scale = shown_scale / 100.0;
                        }
                        ui.end_row();
                    }
                    let volumes = [
                        (shown.master_volume, "game_master_volume", 0),
                        (shown.music_volume, "game_music_volume", 1),
                        (shown.effects_volume, "game_effects_volume", 2),
                    ];
                    for (visible, key, index) in volumes {
                        if !visible {
                            continue;
                        }
                        ui.label(t_in(&language, key));
                        let value = match index {
                            0 => &mut player.master_volume,
                            1 => &mut player.music_volume,
                            _ => &mut player.effects_volume,
                        };
                        percent_slider(ui, value);
                        ui.end_row();
                    }
                    if shown.language && settings.languages.len() > 1 {
                        ui.label(t_in(&language, "game_language"));
                        let current = settings
                            .languages
                            .iter()
                            .find(|l| l.code == language)
                            .map_or_else(String::new, |l| l.name.clone());
                        egui::ComboBox::from_id_salt("game_language")
                            .selected_text(current)
                            .show_ui(ui, |ui| {
                                for lang in &settings.languages {
                                    if ui
                                        .selectable_label(lang.code == language, &lang.name)
                                        .clicked()
                                    {
                                        player.language = lang.code.clone();
                                    }
                                }
                            });
                        ui.end_row();
                    }
                });
            ui.add_space(font * 0.8);
            ui.horizontal_wrapped(|ui| {
                for button in buttons {
                    if ui.button(button_label(*button, &language)).clicked() {
                        pressed = Some(*button);
                    }
                }
                if ui.button(t_in(&language, "game_reset")).clicked() {
                    *player = PlayerOptions {
                        language: player.language.clone(),
                        ..settings.defaults.clone()
                    };
                }
            });
        });
    player.clamp();
    pressed
}
