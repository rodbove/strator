use bevy::prelude::*;
use bevy_egui::{EguiContexts, EguiPrimaryContextPass, egui};
use strator_library::character::CharacterLook;
use strator_project::{Entity3d, EntityKind, MAX_TILE_HEIGHT, MODEL_SIZE, Movement, TileMaterial};

use super::canvas::{Canvas3d, Target};
use super::{Brush, Tool3d, Workspace3d};
use crate::AppState;
use crate::editor::library::{self, LibraryAction};
use crate::editor::ui as shared;
use crate::images::ImageCache;
use crate::iso::IsoView;
use crate::preview3d::ModelPreview;
use crate::view::{self, UiArea};

#[derive(Default)]
struct Requests {
    play: bool,
    close: bool,
}

pub fn plugin(app: &mut App) {
    app.add_systems(
        EguiPrimaryContextPass,
        editor_ui
            .run_if(in_state(AppState::Editor))
            .run_if(resource_exists::<Workspace3d>),
    );
}

#[allow(clippy::too_many_arguments)]
fn editor_ui(
    mut contexts: EguiContexts,
    mut workspace: ResMut<Workspace3d>,
    mut area: ResMut<UiArea>,
    mut brush: ResMut<Brush>,
    mut view: ResMut<IsoView>,
    mut cache: ResMut<ImageCache>,
    canvas: Res<Canvas3d>,
    preview: Res<ModelPreview>,
    mut next: ResMut<NextState<AppState>>,
    mut commands: Commands,
) -> Result {
    let ws = &mut *workspace;
    let ctx = contexts.ctx_mut()?;
    let mut root = view::root_ui(ctx);
    let mut requests = Requests::default();

    top_bar(&mut root, ws, &mut view, &mut requests);
    status_bar(&mut root, ws, &canvas, &view);
    let show = |ui: &mut egui::Ui, look: &CharacterLook, height: f32| {
        let id = preview.show(look)?;
        let size = egui::vec2(height * preview.aspect(), height);
        Some(ui.add(
            egui::Image::new(egui::load::SizedTexture::new(id, size)).sense(egui::Sense::click()),
        ))
    };
    let mut action = None;
    egui::Panel::left("project3d")
        .default_size(260.0)
        .resizable(true)
        .show(&mut root, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                shared::scenes_section(ui, ws);
                ui.separator();
                action = entities_section(ui, ws, &view);
                ui.separator();
                ui.strong("Library");
                library::characters_section(ui, ws);
            });
        });
    egui::Panel::right("inspector3d")
        .default_size(300.0)
        .resizable(true)
        .show(&mut root, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| inspector(ui, ws, &mut brush, &show));
        });
    let viewport = Some(root.available_rect_before_wrap());

    if ws.library_open
        && let Some(found) = library::window(ctx, ws, &show)
    {
        action = Some(found);
    }
    if let Some(LibraryAction::AddToScene { name, look }) = action {
        let mut entity = Entity3d::npc(spawn_point(ws, &view, MODEL_SIZE), look);
        entity.name = name;
        ws.add_entity(entity);
        ws.tool = Tool3d::Select;
    }
    shared::dialogs(ctx, ws);
    view::finish_ui(&mut area, ctx, viewport);
    area.modal_open = ws.dialog.is_some();

    if requests.play {
        if ws.current.is_some() {
            next.set(AppState::Play);
        } else {
            ws.error("Create or open a scene first");
        }
    }
    if requests.close {
        ws.save_if_dirty();
        commands.remove_resource::<Workspace3d>();
        cache.clear();
        next.set(AppState::Launcher);
    }
    Ok(())
}

fn top_bar(root: &mut egui::Ui, ws: &mut Workspace3d, view: &mut IsoView, requests: &mut Requests) {
    egui::Panel::top("toolbar3d").show(root, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.strong(ws.project.name());
            ui.weak(ws.project.kind().label());
            ui.separator();
            let title = match &ws.current {
                Some(name) if ws.dirty() => format!("{name} *"),
                Some(name) => name.clone(),
                None => "No scene".into(),
            };
            ui.label(title);
            ui.separator();
            if ui
                .add_enabled(ws.dirty(), egui::Button::new("Save"))
                .on_hover_text("Ctrl+S")
                .clicked()
            {
                ws.save();
            }
            if ui
                .add_enabled(ws.can_undo(), egui::Button::new("Undo"))
                .on_hover_text("Ctrl+Z")
                .clicked()
            {
                ws.undo();
            }
            if ui
                .add_enabled(ws.can_redo(), egui::Button::new("Redo"))
                .on_hover_text("Ctrl+Shift+Z")
                .clicked()
            {
                ws.redo();
            }
            ui.separator();
            for tool in Tool3d::ALL {
                ui.selectable_value(&mut ws.tool, tool, tool.label())
                    .on_hover_text(tool.hint());
            }
            ui.checkbox(&mut ws.snap, "Snap");
            ui.separator();
            if ui
                .button("⟲")
                .on_hover_text("Q: rotate view left")
                .clicked()
            {
                view.rotate(-1);
            }
            if ui
                .button("⟳")
                .on_hover_text("E: rotate view right")
                .clicked()
            {
                view.rotate(1);
            }
            ui.separator();
            if ui
                .add_enabled(ws.current.is_some(), egui::Button::new("Play"))
                .on_hover_text("F5")
                .clicked()
            {
                requests.play = true;
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("Close project").clicked() {
                    requests.close = true;
                }
            });
        });
    });
}

fn status_bar(root: &mut egui::Ui, ws: &Workspace3d, canvas: &Canvas3d, view: &IsoView) {
    egui::Panel::bottom("status3d").show(root, |ui| {
        ui.horizontal(|ui| {
            if let Some(status) = &ws.status {
                if status.error {
                    ui.colored_label(ui.visuals().error_fg_color, &status.text);
                } else {
                    ui.label(&status.text);
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.monospace(format!("view {:.0}", view.height));
                match canvas.hover {
                    Some(Target::Tile { x, z, .. }) => {
                        let height = ws.scene.tile(x, z).map_or(0, |t| t.height);
                        ui.monospace(format!("tile {x}, {z}  height {height}"));
                    }
                    Some(target) => {
                        let p = target.point();
                        ui.monospace(format!("x {:.1}  y {:.1}  z {:.1}", p.x, p.y, p.z));
                    }
                    None => {}
                }
            });
        });
    });
}

fn spawn_point(ws: &Workspace3d, view: &IsoView, size: Vec3) -> Vec3 {
    let x = view.focus.x.floor() + 0.5;
    let z = view.focus.z.floor() + 0.5;
    Vec3::new(x, ws.ground_at(x, z) + size.y * 0.5, z)
}

fn entities_section(
    ui: &mut egui::Ui,
    ws: &mut Workspace3d,
    view: &IsoView,
) -> Option<LibraryAction> {
    let mut action = None;
    let open = ws.current.is_some();
    library::section_title(ui, "Entities", |ui| {
        ui.add_enabled_ui(open, |ui| {
            ui.menu_button("+", |ui| {
                if ui.button("Box").clicked() {
                    let at = spawn_point(ws, view, Vec3::ONE);
                    ws.add_entity(Entity3d::block(at, Vec3::ONE));
                    ui.close();
                }
                let has_player = ws.scene.player().is_some();
                if ui
                    .add_enabled(!has_player, egui::Button::new("Player"))
                    .clicked()
                {
                    let at = spawn_point(ws, view, MODEL_SIZE);
                    ws.add_entity(Entity3d::player(at));
                    ui.close();
                }
                ui.separator();
                ui.menu_button("Character", |ui| {
                    action = library::character_menu(ui, ws);
                });
            })
            .response
            .on_hover_text("Add to the scene");
        });
    });
    if !open {
        ui.weak("Open a scene to edit it.");
        return None;
    }
    ui.weak(format!("{} tiles", ws.scene.tiles.len()));
    let mut clicked = None;
    for entity in ws.scene.entities.iter().rev() {
        let text = format!("{}  ·  {}", entity.name, entity.kind.label());
        if ui
            .selectable_label(ws.selected == Some(entity.id), text)
            .clicked()
        {
            clicked = Some(entity.id);
        }
    }
    if clicked.is_some() {
        ws.selected = clicked;
        ws.tool = Tool3d::Select;
    }
    action
}

fn inspector(ui: &mut egui::Ui, ws: &mut Workspace3d, brush: &mut Brush, show: library::ShowLook) {
    if ws.current.is_none() {
        ui.strong("Inspector");
        ui.weak("Nothing selected.");
        return;
    }
    if matches!(ws.tool, Tool3d::Paint) {
        brush_settings(ui, brush);
        ui.separator();
    }
    let Some(id) = ws.selected.filter(|id| ws.scene.get(*id).is_some()) else {
        scene_settings(ui, ws);
        return;
    };
    let entity = ws.scene.get_mut(id).expect("selected entity exists");
    ui.strong(format!("{} #{}", entity.kind.label(), entity.id));
    ui.add_space(4.0);
    egui::Grid::new("inspector3d")
        .num_columns(2)
        .spacing([10.0, 6.0])
        .show(ui, |ui| {
            ui.label("Name");
            ui.text_edit_singleline(&mut entity.name);
            ui.end_row();

            if !matches!(entity.kind, EntityKind::Player(_)) {
                ui.label("Type");
                let mut solid = entity.kind == EntityKind::Block;
                egui::ComboBox::from_id_salt("kind3d")
                    .selected_text(entity.kind.label())
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut solid, true, "Block (solid)");
                        ui.selectable_value(&mut solid, false, "Decor (no collision)");
                    });
                entity.kind = if solid {
                    EntityKind::Block
                } else {
                    EntityKind::Decor
                };
                ui.end_row();
            }

            ui.label("Position");
            ui.horizontal(|ui| {
                for (axis, value) in [
                    ("x ", &mut entity.position.x),
                    ("y ", &mut entity.position.y),
                    ("z ", &mut entity.position.z),
                ] {
                    ui.add(egui::DragValue::new(value).prefix(axis).speed(0.05));
                }
            });
            ui.end_row();

            ui.label("Size");
            ui.horizontal(|ui| {
                for (axis, value) in [
                    ("w ", &mut entity.size.x),
                    ("h ", &mut entity.size.y),
                    ("d ", &mut entity.size.z),
                ] {
                    ui.add(
                        egui::DragValue::new(value)
                            .prefix(axis)
                            .speed(0.05)
                            .range(0.05..=100.0),
                    );
                }
            });
            ui.end_row();

            if entity.character.is_none() {
                ui.label("Color");
                shared::color_edit(ui, &mut entity.color);
                ui.end_row();
            }

            if let EntityKind::Player(settings) = &mut entity.kind {
                ui.label("Speed");
                ui.add(
                    egui::DragValue::new(&mut settings.speed)
                        .speed(0.1)
                        .range(0.0..=50.0),
                );
                ui.end_row();
                ui.label("Jump speed");
                ui.add(
                    egui::DragValue::new(&mut settings.jump_speed)
                        .speed(0.1)
                        .range(0.0..=50.0),
                );
                ui.end_row();
            }
        });
    ui.add_space(8.0);
    library::inspector_section(ui, ws, show);
    ui.add_space(8.0);
    ui.horizontal_wrapped(|ui| {
        if ui.button("Duplicate").on_hover_text("Ctrl+D").clicked() {
            ws.duplicate_selected();
        }
        if ui.button("Delete").on_hover_text("Delete key").clicked() {
            ws.delete_selected();
        }
    });
    ui.weak("Arrows move, Page Up/Down change height.");
}

fn brush_settings(ui: &mut egui::Ui, brush: &mut Brush) {
    ui.strong("Brush");
    egui::Grid::new("brush")
        .num_columns(2)
        .spacing([10.0, 6.0])
        .show(ui, |ui| {
            ui.label("Material");
            ui.horizontal_wrapped(|ui| {
                for material in TileMaterial::ALL {
                    let [r, g, b] = material.color();
                    let fill = egui::Color32::from_rgb(
                        (r * 255.0) as u8,
                        (g * 255.0) as u8,
                        (b * 255.0) as u8,
                    );
                    let selected = brush.material == material;
                    let button =
                        egui::Button::new(material.label())
                            .fill(fill)
                            .stroke(if selected {
                                egui::Stroke::new(2.0, egui::Color32::WHITE)
                            } else {
                                egui::Stroke::NONE
                            });
                    if ui.add(button).clicked() {
                        brush.material = material;
                    }
                }
            });
            ui.end_row();
            ui.label("Height");
            ui.add(egui::DragValue::new(&mut brush.height).range(-4..=MAX_TILE_HEIGHT));
            ui.end_row();
        });
}

fn scene_settings(ui: &mut egui::Ui, ws: &mut Workspace3d) {
    ui.strong("Scene");
    ui.add_space(4.0);
    let scene = &mut ws.scene;
    egui::Grid::new("scene3d")
        .num_columns(2)
        .spacing([10.0, 6.0])
        .show(ui, |ui| {
            ui.label("Gravity");
            ui.add(
                egui::DragValue::new(&mut scene.gravity)
                    .speed(0.5)
                    .range(0.0..=200.0),
            );
            ui.end_row();
            ui.label("Background");
            shared::color_edit(ui, &mut scene.background);
            ui.end_row();
            ui.label("Movement");
            egui::ComboBox::from_id_salt("movement")
                .selected_text(scene.movement.label())
                .show_ui(ui, |ui| {
                    for movement in Movement::ALL {
                        ui.selectable_value(&mut scene.movement, movement, movement.label());
                    }
                });
            ui.end_row();
        });
    ui.add_space(8.0);
    ui.weak("Select an entity to edit it.");
    ui.weak("Q and E rotate the view. Middle or right drag pans.");
}
