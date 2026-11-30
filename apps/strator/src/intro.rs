use std::collections::HashMap;

use bevy::prelude::*;
use bevy_egui::{EguiContexts, EguiPrimaryContextPass, egui};
use strator_project::{ButtonAction, ItemKind, Screen};

use crate::AppState;
use crate::images::ImageCache;
use crate::options::{self, GameRun, PanelButton, PlayerStore};
use crate::startup_view::{self, Frame, Layout};
use crate::workspace::{SceneDoc, Workspace};

#[derive(Debug, Clone)]
enum Stage {
    Strator,
    Splash(Screen),
    Menu(Screen),
}

#[derive(Resource)]
pub struct IntroRun {
    stages: Vec<Stage>,
    index: usize,
    time: f32,
    focus: Option<u64>,
    settings_open: bool,
    hover: HashMap<u64, f32>,
    press: Option<(u64, f32)>,
}

impl IntroRun {
    fn new(stages: Vec<Stage>) -> Self {
        Self {
            stages,
            index: 0,
            time: 0.0,
            focus: None,
            settings_open: false,
            hover: HashMap::new(),
            press: None,
        }
    }
}

#[derive(Resource, Debug, Clone, Default)]
pub struct PlayChoice(pub Option<String>);

const HOVER_SPEED: f32 = 12.0;
const PRESS_TIME: f32 = 0.12;

pub fn plugin(app: &mut App) {
    app.add_systems(
        EguiPrimaryContextPass,
        intro_ui
            .run_if(in_state(AppState::Intro))
            .run_if(resource_exists::<IntroRun>)
            .run_if(resource_exists::<GameRun>),
    )
    .add_systems(OnExit(AppState::Intro), |mut commands: Commands| {
        commands.remove_resource::<IntroRun>();
    });
}

pub fn chosen_scene<S: SceneDoc>(
    ws: &Workspace<S>,
    choice: Option<&PlayChoice>,
) -> (String, Option<S>) {
    let current = ws.current.clone().unwrap_or_default();
    let Some(name) = choice
        .and_then(|c| c.0.clone())
        .filter(|name| *name != current)
    else {
        return (current, None);
    };
    match ws.project.load_scene::<S>(&name) {
        Ok(scene) => (name, Some(scene)),
        Err(e) => {
            warn!("cannot open scene {name}: {e}");
            (current, None)
        }
    }
}

pub fn begin<S: SceneDoc>(
    ws: &Workspace<S>,
    commands: &mut Commands,
    next: &mut NextState<AppState>,
) {
    commands.remove_resource::<PlayChoice>();
    let startup = &ws.startup;
    let run = GameRun {
        settings: startup.settings.clone(),
        menu: startup.menu.clone(),
        project: ws.project.clone(),
        assets: startup_view::used_assets(startup),
    };
    let defaults = startup.settings.defaults.clone();
    commands.queue(move |world: &mut World| {
        world.resource_mut::<PlayerStore>().start(&defaults);
    });
    let mut stages = Vec::new();
    if startup.play_test.splashes {
        stages.push(Stage::Strator);
        stages.extend(startup.splashes.iter().cloned().map(Stage::Splash));
    }
    if startup.play_test.menu
        && let Some(menu) = &startup.menu
    {
        stages.push(Stage::Menu(menu.clone()));
    }
    commands.insert_resource(run);
    if stages.is_empty() {
        next.set(AppState::Play);
        return;
    }
    commands.insert_resource(IntroRun::new(stages));
    next.set(AppState::Intro);
}

pub fn menu_only(commands: &mut Commands, menu: Screen) {
    commands.remove_resource::<PlayChoice>();
    commands.insert_resource(IntroRun::new(vec![Stage::Menu(menu)]));
}

pub fn restart(commands: &mut Commands, next: &mut NextState<AppState>, scene: &str) {
    commands.insert_resource(PlayChoice(Some(scene.to_string())));
    commands.insert_resource(IntroRun::new(Vec::new()));
    next.set(AppState::Intro);
}

struct Pressed {
    held: bool,
    escape: bool,
    stop: bool,
    any: bool,
    confirm: bool,
    up: bool,
    down: bool,
    click: Option<egui::Pos2>,
}

fn read_input(ctx: &egui::Context) -> Pressed {
    ctx.input(|i| {
        let key = |k| i.key_pressed(k);
        Pressed {
            held: i.pointer.primary_down(),
            escape: key(egui::Key::Escape),
            stop: key(egui::Key::F6),
            any: i.events.iter().any(|e| {
                matches!(
                    e,
                    egui::Event::Key {
                        pressed: true,
                        repeat: false,
                        ..
                    }
                )
            }) || i.pointer.any_click(),
            confirm: key(egui::Key::Enter) || key(egui::Key::Space),
            up: key(egui::Key::ArrowUp) || (key(egui::Key::Tab) && i.modifiers.shift),
            down: key(egui::Key::ArrowDown) || (key(egui::Key::Tab) && !i.modifiers.shift),
            click: i
                .pointer
                .primary_clicked()
                .then(|| i.pointer.interact_pos())
                .flatten(),
        }
    })
}

#[allow(clippy::too_many_arguments)]
fn intro_ui(
    mut contexts: EguiContexts,
    mut run: ResMut<IntroRun>,
    game: Res<GameRun>,
    mut store: ResMut<PlayerStore>,
    mut cache: ResMut<ImageCache>,
    mut images: ResMut<Assets<Image>>,
    mut next: ResMut<NextState<AppState>>,
    mut commands: Commands,
    time: Res<Time>,
) -> Result {
    let run = &mut *run;
    let textures = startup_view::textures(
        &game.assets,
        &game.project,
        &mut cache,
        &mut images,
        &mut contexts,
    );
    let ctx = contexts.ctx_mut()?;
    let input = read_input(ctx);
    if input.stop {
        next.set(AppState::Editor);
        return Ok(());
    }
    if input.escape {
        if run.settings_open {
            run.settings_open = false;
        } else {
            next.set(AppState::Editor);
        }
        return Ok(());
    }
    let Some(stage) = run.stages.get(run.index).cloned() else {
        next.set(AppState::Play);
        return Ok(());
    };
    let delta = time.delta_secs().min(0.1);
    run.time += delta;
    let area = ctx.viewport_rect();
    let mut layout = Layout::fit(area);
    layout.text_scale = store.current.text_scale;
    let language = game.language(&store.current);
    let language = language.as_deref();
    let painter = ctx.layer_painter(egui::LayerId::background());
    let mut advance = false;
    match &stage {
        Stage::Strator | Stage::Splash(_) => {
            let screen = match &stage {
                Stage::Splash(screen) => screen.clone(),
                _ => startup_view::strator_screen(),
            };
            match stage {
                Stage::Strator => startup_view::paint_strator(&painter, &layout),
                _ => {
                    let frame = Frame {
                        time: Some(run.time),
                        language,
                        ..Frame::default()
                    };
                    startup_view::paint(&painter, &layout, &screen, &textures, &frame);
                }
            }
            startup_view::fade(&painter, screen.alpha(run.time));
            let skipped = input.any && screen.skip.allowed(run.time);
            advance = skipped || run.time >= screen.duration;
        }
        Stage::Menu(screen) if run.settings_open => {
            painter.rect_filled(area, 0.0, startup_view::rgb(game.settings.style.backdrop));
            let mut ui = egui::Ui::new(
                ctx.clone(),
                "menu_settings".into(),
                egui::UiBuilder::new()
                    .layer_id(egui::LayerId::background())
                    .max_rect(area),
            );
            let _ = screen;
            if options::panel(
                &mut ui,
                layout.canvas,
                &game.settings,
                &mut store.current,
                layout.scale,
                &[PanelButton::Back],
            )
            .is_some()
            {
                run.settings_open = false;
            }
        }
        Stage::Menu(screen) => {
            let buttons: Vec<u64> = screen.buttons().map(|b| b.id).collect();
            let now = Some(run.time);
            let hovered = ctx.pointer_hover_pos().and_then(|pos| {
                screen
                    .buttons()
                    .filter(|b| startup_view::item_area(&layout, b, now).contains(pos))
                    .last()
                    .map(|b| b.id)
            });
            if hovered.is_some() {
                run.focus = hovered;
            }
            let step = |current: Option<u64>, delta: isize| -> Option<u64> {
                if buttons.is_empty() {
                    return None;
                }
                let index = current
                    .and_then(|id| buttons.iter().position(|b| *b == id))
                    .map_or(0, |i| {
                        (i as isize + delta).rem_euclid(buttons.len() as isize) as usize
                    });
                Some(buttons[index])
            };
            if input.down {
                run.focus = step(run.focus, 1);
            }
            if input.up {
                run.focus = step(run.focus, -1);
            }
            for id in &buttons {
                let target = if run.focus == Some(*id) { 1.0 } else { 0.0 };
                let value = run.hover.entry(*id).or_insert(0.0);
                *value += (target - *value) * (delta * HOVER_SPEED).min(1.0);
            }
            if run.press.is_none() {
                let clicked = input.click.and(hovered);
                let confirmed = if input.confirm { run.focus } else { None };
                if let Some(id) = clicked.or(confirmed) {
                    run.press = Some((id, PRESS_TIME));
                }
            }
            let held = hovered.filter(|_| input.held);
            let frame = Frame {
                time: now,
                hover: Some(&run.hover),
                pressed: run.press.map(|(id, _)| id).or(held),
                language,
            };
            let fade_in = (run.time / screen.fade.max(0.001)).clamp(0.0, 1.0);
            startup_view::paint(&painter, &layout, screen, &textures, &frame);
            startup_view::fade(&painter, fade_in);
            let released = match &mut run.press {
                Some((id, left)) => {
                    *left -= delta;
                    (*left <= 0.0).then_some(*id)
                }
                None => None,
            };
            if released.is_some() {
                run.press = None;
            }
            if let Some(id) = released
                && let Some(ItemKind::Button { action, .. }) = screen.get(id).map(|b| &b.kind)
            {
                match action {
                    ButtonAction::Start => {
                        commands.insert_resource(PlayChoice(None));
                        next.set(AppState::Play);
                    }
                    ButtonAction::Scene(name) => {
                        commands.insert_resource(PlayChoice(Some(name.clone())));
                        next.set(AppState::Play);
                    }
                    ButtonAction::Settings => run.settings_open = true,
                    ButtonAction::Menu => match game.menu.clone() {
                        Some(menu) => {
                            run.stages = vec![Stage::Menu(menu)];
                            run.index = 0;
                            run.time = 0.0;
                            run.focus = None;
                            run.hover.clear();
                        }
                        None => {
                            commands.insert_resource(PlayChoice(None));
                            next.set(AppState::Play);
                        }
                    },
                    ButtonAction::Quit => next.set(AppState::Editor),
                }
            }
        }
    }
    if advance {
        run.index += 1;
        run.time = 0.0;
        run.focus = None;
        if run.index >= run.stages.len() {
            next.set(AppState::Play);
        }
    }
    Ok(())
}
