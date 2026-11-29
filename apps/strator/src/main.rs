mod editor;
mod images;
mod launcher;
mod play;
mod recent;
mod view;

use bevy::prelude::*;
use bevy::window::WindowCloseRequested;
use bevy_egui::EguiPlugin;

#[derive(States, Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum AppState {
    #[default]
    Launcher,
    Editor,
    Play,
}

fn main() {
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
    ))
    .add_systems(Last, close_requested)
    .run();
}

fn close_requested(
    mut requests: MessageReader<WindowCloseRequested>,
    workspace: Option<ResMut<editor::Workspace>>,
    mut commands: Commands,
) {
    let windows: Vec<Entity> = requests.read().map(|r| r.window).collect();
    if windows.is_empty() {
        return;
    }
    if let Some(mut workspace) = workspace {
        workspace.save_if_dirty();
    }
    for window in windows {
        commands.entity(window).despawn();
    }
}
