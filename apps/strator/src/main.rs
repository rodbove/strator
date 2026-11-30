mod draw;
mod editor;
mod editor3d;
mod game3d;
mod history;
mod i18n;
mod images;
mod intro;
mod iso;
mod launcher;
mod model;
mod options;
mod play;
mod play3d;
mod preview3d;
mod recent;
mod startup_view;
mod view;
mod workspace;

use bevy::prelude::*;
use bevy::window::WindowCloseRequested;
use bevy_egui::EguiPlugin;

#[derive(States, Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum AppState {
    #[default]
    Launcher,
    Editor,
    Intro,
    Play,
}

fn main() {
    i18n::init();
    let mut app = App::new();
    if let Some(path) = std::env::args_os().nth(1) {
        app.insert_resource(launcher::StartupProject(path.into()));
    }
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "Strator".into(),
            resolution: (1440, 900).into(),
            ..default()
        }),
        close_when_requested: false,
        ..default()
    }))
    .add_plugins(EguiPlugin::default())
    .init_state::<AppState>()
    .add_plugins((
        view::plugin,
        images::plugin,
        launcher::plugin,
        editor::plugin,
        play::plugin,
        iso::plugin,
        model::plugin,
        editor3d::plugin,
        play3d::plugin,
        preview3d::plugin,
        intro::plugin,
        options::plugin,
    ))
    .add_systems(Last, close_requested)
    .run();
}

fn close_requested(
    mut requests: MessageReader<WindowCloseRequested>,
    workspace: Option<ResMut<editor::Workspace>>,
    workspace3d: Option<ResMut<editor3d::Workspace3d>>,
    mut commands: Commands,
) {
    let windows: Vec<Entity> = requests.read().map(|r| r.window).collect();
    if windows.is_empty() {
        return;
    }
    if let Some(mut workspace) = workspace {
        workspace.save_if_dirty();
    }
    if let Some(mut workspace) = workspace3d {
        workspace.save_if_dirty();
    }
    for window in windows {
        commands.entity(window).despawn();
    }
}
