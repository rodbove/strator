use std::path::{Path, PathBuf};

use bevy::prelude::*;
use bevy_egui::{EguiContexts, EguiPrimaryContextPass, egui};
use strator_project::{MANIFEST_FILE, Project, ProjectKind};

use crate::AppState;
use crate::editor::Workspace;
use crate::editor3d::Workspace3d;
use crate::recent::{self, Recent};
use crate::view::{self, UiArea, ViewCamera};

#[derive(Resource)]
struct Launcher {
    recent: Recent,
    name: String,
    location: PathBuf,
    kind: ProjectKind,
    error: Option<String>,
}

impl Default for Launcher {
    fn default() -> Self {
        Self {
            recent: Recent::load(),
            name: "My Game".into(),
            location: recent::default_location(),
            kind: ProjectKind::TwoD,
            error: None,
        }
    }
}

pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(AppState::Launcher), enter)
        .add_systems(
            EguiPrimaryContextPass,
            launcher_ui
                .run_if(in_state(AppState::Launcher))
                .run_if(resource_exists::<Launcher>),
        );
}

#[derive(Resource)]
pub struct StartupProject(pub PathBuf);

fn enter(
    mut commands: Commands,
    mut clear: ResMut<ClearColor>,
    startup: Option<Res<StartupProject>>,
    mut next: ResMut<NextState<AppState>>,
    mut view: ResMut<ViewCamera>,
) {
    clear.0 = Color::srgb(0.08, 0.09, 0.11);
    let mut launcher = Launcher::default();
    if let Some(startup) = startup {
        commands.remove_resource::<StartupProject>();
        match Project::open(&startup.0) {
            Ok(project) => {
                open(project, &mut launcher, &mut commands, &mut next, &mut view);
                if launcher.error.is_none() {
                    return;
                }
            }
            Err(e) => launcher.error = Some(e.to_string()),
        }
    }
    commands.insert_resource(launcher);
}

enum Action {
    Create,
    Open(PathBuf),
    Browse,
    Forget(PathBuf),
}

fn launcher_ui(
    mut contexts: EguiContexts,
    mut launcher: ResMut<Launcher>,
    mut area: ResMut<UiArea>,
    mut commands: Commands,
    mut next: ResMut<NextState<AppState>>,
    mut view: ResMut<ViewCamera>,
) -> Result {
    let ctx = contexts.ctx_mut()?;
    let mut root = view::root_ui(ctx);
    let mut action = None;

    egui::CentralPanel::default().show(&mut root, |ui| {
        ui.vertical_centered(|ui| {
            ui.add_space(48.0);
            ui.heading(egui::RichText::new("Strator").size(40.0).strong());
            ui.label("Game maker");
            ui.add_space(32.0);
        });

        let width = 560.0_f32.min(ui.available_width());
        let margin = ((ui.available_width() - width) * 0.5).max(0.0);
        ui.horizontal(|ui| {
            ui.add_space(margin);
            ui.vertical(|ui| {
                ui.set_width(width);
                new_project(ui, &mut launcher, &mut action);
                ui.add_space(16.0);
                recent_projects(ui, &launcher, &mut action);
            });
        });
    });

    view::finish_ui(&mut area, ctx, None);

    match action {
        Some(Action::Create) => {
            let created = Project::create(&launcher.location, &launcher.name, launcher.kind);
            match created {
                Ok(project) => {
                    open(project, &mut launcher, &mut commands, &mut next, &mut view);
                }
                Err(e) => launcher.error = Some(e.to_string()),
            }
        }
        Some(Action::Open(path)) => match Project::open(&path) {
            Ok(project) => open(project, &mut launcher, &mut commands, &mut next, &mut view),
            Err(e) => launcher.error = Some(e.to_string()),
        },
        Some(Action::Browse) => {
            if let Some(dir) = rfd::FileDialog::new()
                .set_directory(existing_parent(&launcher.location))
                .pick_folder()
            {
                launcher.location = dir;
            }
        }
        Some(Action::Forget(path)) => launcher.recent.remove(&path),
        None => {}
    }
    Ok(())
}

fn new_project(ui: &mut egui::Ui, launcher: &mut Launcher, action: &mut Option<Action>) {
    ui.group(|ui| {
        ui.set_width(ui.available_width());
        ui.strong("New project");
        ui.add_space(6.0);
        egui::Grid::new("new_project")
            .num_columns(2)
            .spacing([12.0, 8.0])
            .show(ui, |ui| {
                ui.label("Name");
                ui.add(egui::TextEdit::singleline(&mut launcher.name).desired_width(f32::INFINITY));
                ui.end_row();

                ui.label("Location");
                ui.horizontal(|ui| {
                    if ui.button("Browse...").clicked() {
                        *action = Some(Action::Browse);
                    }
                    ui.label(launcher.location.display().to_string());
                });
                ui.end_row();

                ui.label("Type");
                ui.horizontal(|ui| {
                    ui.radio_value(&mut launcher.kind, ProjectKind::TwoD, "2D");
                    ui.radio_value(&mut launcher.kind, ProjectKind::ThreeD, "3D");
                    if launcher.kind == ProjectKind::ThreeD {
                        ui.weak("(3D editor is not available yet)");
                    }
                });
                ui.end_row();
            });
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if ui.button("Create project").clicked() {
                *action = Some(Action::Create);
            }
            if ui.button("Open project...").clicked()
                && let Some(dir) = rfd::FileDialog::new()
                    .set_title(format!("Select a folder that contains {MANIFEST_FILE}"))
                    .pick_folder()
            {
                *action = Some(Action::Open(dir));
            }
        });
        if let Some(error) = &launcher.error {
            ui.colored_label(ui.visuals().error_fg_color, error);
        }
    });
}

fn recent_projects(ui: &mut egui::Ui, launcher: &Launcher, action: &mut Option<Action>) {
    ui.group(|ui| {
        ui.set_width(ui.available_width());
        ui.strong("Recent projects");
        ui.add_space(6.0);
        if launcher.recent.projects.is_empty() {
            ui.weak("No recent projects.");
            return;
        }
        egui::ScrollArea::vertical()
            .max_height(320.0)
            .show(ui, |ui| {
                for path in &launcher.recent.projects {
                    let exists = path.join(MANIFEST_FILE).is_file();
                    ui.horizontal(|ui| {
                        if ui
                            .small_button("x")
                            .on_hover_text("Remove from list")
                            .clicked()
                        {
                            *action = Some(Action::Forget(path.clone()));
                        }
                        let name = path.file_name().map_or_else(
                            || path.display().to_string(),
                            |n| n.to_string_lossy().into_owned(),
                        );
                        let open = ui.add_enabled(exists, egui::Button::new(name).frame(false));
                        if open.clicked() {
                            *action = Some(Action::Open(path.clone()));
                        }
                        ui.weak(path.display().to_string());
                    });
                }
            });
    });
}

fn open(
    project: Project,
    launcher: &mut Launcher,
    commands: &mut Commands,
    next: &mut NextState<AppState>,
    view: &mut ViewCamera,
) {
    launcher.recent.push(project.root());
    let opened = match project.kind() {
        ProjectKind::TwoD => Workspace::open(project).map(|w| commands.insert_resource(w)),
        ProjectKind::ThreeD => Workspace3d::open(project).map(|w| commands.insert_resource(w)),
    };
    match opened {
        Ok(()) => {
            *view = ViewCamera::default();
            commands.remove_resource::<Launcher>();
            next.set(AppState::Editor);
        }
        Err(e) => launcher.error = Some(e.to_string()),
    }
}

fn existing_parent(path: &Path) -> PathBuf {
    path.ancestors()
        .find(|p| p.is_dir())
        .map_or_else(|| PathBuf::from("/"), Path::to_path_buf)
}
