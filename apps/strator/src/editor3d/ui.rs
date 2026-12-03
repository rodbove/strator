use bevy::prelude::*;
use bevy_egui::{EguiContexts, EguiPrimaryContextPass, egui};
use strator_library::character::CharacterLook;
use strator_project::{Entity3d, EntityKind, MAX_TILE_HEIGHT, MODEL_SIZE, Movement, TileMaterial};

use super::canvas::{Canvas3d, Target};
use super::game_ui;
use super::motion_ui;
use super::{Brush, Tool3d, Workspace3d};
use crate::AppState;
use crate::editor::global;
use crate::editor::library::{self, LibraryAction};
use crate::editor::startup;
use crate::editor::ui as shared;
use crate::i18n::{self, t, tf};
use crate::images::ImageCache;
use crate::iso::IsoView;
use crate::preview3d::{ModelPreview, PreviewSlot};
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
    mut images: ResMut<Assets<Image>>,
    mut canvas: ResMut<Canvas3d>,
    preview: Res<ModelPreview>,
    mut next: ResMut<NextState<AppState>>,
    mut commands: Commands,
) -> Result {
    let ws = &mut *workspace;
    let textures = if ws.startup_edit.is_some() {
        crate::startup_view::textures(
            &ws.assets,
            &ws.project,
            &mut cache,
            &mut images,
            &mut contexts,
        )
    } else {
        Default::default()
    };
    let ctx = contexts.ctx_mut()?;
    let mut root = view::root_ui(ctx);
    let mut requests = Requests::default();

    top_bar(&mut root, ws, &mut view, &mut requests);
    status_bar(&mut root, ws, &canvas, &view);
    let show = |ui: &mut egui::Ui, look: &CharacterLook, height: f32| {
        let id = preview.show(PreviewSlot::Character, look)?;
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
                library::section_title(ui, &t("library"), |ui| library::shared_button(ui, ws));
                library::characters_section(ui, ws);
                ui.add_space(6.0);
                motion_ui::movements_section(ui, ws);
            });
        });
    egui::Panel::right("inspector3d")
        .default_size(300.0)
        .resizable(true)
        .show(&mut root, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                if ws.startup_edit.is_some() {
                    startup::inspector(ui, ws);
                } else {
                    inspector(ui, ws, &mut brush, &show, &mut canvas.pick_path);
                }
            });
        });
    let mut startup_requests = startup::StartupRequests::default();
    let viewport = if ws.startup_edit.is_some() {
        let rect = root.available_rect_before_wrap();
        let mut child = root.new_child(egui::UiBuilder::new().max_rect(rect));
        startup::view(&mut child, ws, &textures, &mut startup_requests);
        startup::shortcuts(ctx, ws);
        None
    } else {
        Some(root.available_rect_before_wrap())
    };
    if startup_requests.import {
        startup::import_images(ws, &mut cache);
    }

    if ws.library_open
        && let Some(found) = library::window(ctx, ws, &show, &mut motion_ui::target_slots)
    {
        action = Some(found);
    }
    global::window(ctx, ws, true, false);
    motion_ui::editor_window(ctx, ws, &preview);
    if let Some(LibraryAction::AddToScene {
        name,
        look,
        motions,
    }) = action
    {
        let mut entity = Entity3d::npc(spawn_point(ws, &view, MODEL_SIZE), look);
        entity.name = name;
        entity.motions = motions;
        ws.add_entity(entity);
        ws.tool = Tool3d::Select;
    }
    shared::dialogs(ctx, ws);
    view::finish_ui(&mut area, ctx, viewport);
    area.modal_open = ws.dialog.is_some();

    if requests.play {
        if ws.current.is_some() {
            crate::intro::begin(ws, &mut commands, &mut next);
        } else {
            ws.error(t("create_or_open_a_scene_first"));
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
                None => t("no_scene"),
            };
            ui.label(title);
            ui.separator();
            if ui
                .add_enabled(ws.dirty(), egui::Button::new(t("save")))
                .on_hover_text("Ctrl+S")
                .clicked()
            {
                ws.save();
            }
            if ui
                .add_enabled(ws.can_undo(), egui::Button::new(t("undo")))
                .on_hover_text("Ctrl+Z")
                .clicked()
            {
                ws.undo();
            }
            if ui
                .add_enabled(ws.can_redo(), egui::Button::new(t("redo")))
                .on_hover_text("Ctrl+Shift+Z")
                .clicked()
            {
                ws.redo();
            }
            ui.separator();
            if ws.startup_edit.is_none() {
                for tool in Tool3d::ALL {
                    ui.selectable_value(&mut ws.tool, tool, tool.label())
                        .on_hover_text(tool.hint());
                }
            }
            ui.checkbox(&mut ws.snap, t("snap"));
            if ws.startup_edit.is_none() {
                ui.separator();
                if ui
                    .button("⟲")
                    .on_hover_text(t("q_rotate_view_left"))
                    .clicked()
                {
                    view.rotate(-1);
                }
                if ui
                    .button("⟳")
                    .on_hover_text(t("e_rotate_view_right"))
                    .clicked()
                {
                    view.rotate(1);
                }
            }
            ui.separator();
            startup::toggle(ui, ws);
            ui.separator();
            if ui
                .add_enabled(ws.current.is_some(), egui::Button::new(t("play")))
                .on_hover_text("F5")
                .clicked()
            {
                requests.play = true;
            }
            startup::play_options(ui, ws);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button(t("close_project")).clicked() {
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
                ui.monospace(tf(
                    "status_view",
                    &[("size", &format!("{:.0}", view.height))],
                ));
                match canvas.hover {
                    Some(Target::Tile { x, z, .. }) => {
                        let height = ws.scene.tile(x, z).map_or(0, |t| t.height);
                        ui.monospace(tf(
                            "status_tile",
                            &[("x", &x), ("z", &z), ("height", &height)],
                        ));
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
    library::section_title(ui, &t("entities"), |ui| {
        ui.add_enabled_ui(open, |ui| {
            ui.menu_button("+", |ui| {
                if ui.button(t("box")).clicked() {
                    let at = spawn_point(ws, view, Vec3::ONE);
                    ws.add_entity(Entity3d::block(at, Vec3::ONE));
                    ui.close();
                }
                let has_player = ws.scene.player().is_some();
                if ui
                    .add_enabled(!has_player, egui::Button::new(t("player")))
                    .clicked()
                {
                    let at = spawn_point(ws, view, MODEL_SIZE);
                    ws.add_entity(Entity3d::player(at));
                    ui.close();
                }
                if ui
                    .button(t("pickup"))
                    .on_hover_text(t("pickup_hint"))
                    .clicked()
                {
                    let size = Vec3::splat(strator_project::PICKUP_SIZE);
                    let at = spawn_point(ws, view, size);
                    ws.add_entity(Entity3d::pickup(at));
                    ui.close();
                }
                if ui
                    .button(t("rival"))
                    .on_hover_text(t("rival_hint"))
                    .clicked()
                {
                    let mut look = CharacterLook::default();
                    look.top.color = [170, 50, 50];
                    let at = spawn_point(ws, view, MODEL_SIZE);
                    ws.add_entity(Entity3d::rival(at, look));
                    ui.close();
                }
                if ui
                    .button(t("trigger"))
                    .on_hover_text(t("trigger_hint"))
                    .clicked()
                {
                    let size = Vec3::new(1.0, 2.0, 1.0);
                    let at = spawn_point(ws, view, size);
                    ws.add_entity(Entity3d::trigger(at, &t("trigger_default_text")));
                    ui.close();
                }
                if ui
                    .button(t("door"))
                    .on_hover_text(t("door_hint_editor"))
                    .clicked()
                {
                    let size = Vec3::new(1.0, 2.0, 1.0);
                    let at = spawn_point(ws, view, size);
                    let current = ws.current.clone().unwrap_or_default();
                    let target = ws
                        .scenes
                        .iter()
                        .find(|s| **s != current)
                        .cloned()
                        .unwrap_or(current);
                    ws.add_entity(Entity3d::door(at, &target));
                    ui.close();
                }
                if ui
                    .button(t("arrival"))
                    .on_hover_text(t("arrival_hint"))
                    .clicked()
                {
                    let size = Vec3::new(1.0, 0.2, 1.0);
                    let at = spawn_point(ws, view, size);
                    let number = ws.scene.arrival_names().len() + 1;
                    ws.add_entity(Entity3d::arrival(at, &format!("{} {number}", t("arrival"))));
                    ui.close();
                }
                ui.separator();
                ui.menu_button(t("character"), |ui| {
                    action = library::character_menu(ui, ws);
                });
            })
            .response
            .on_hover_text(t("add_to_the_scene"));
        });
    });
    if !open {
        ui.weak(t("open_a_scene_to_edit_it"));
        return None;
    }
    ui.weak(tf("tile_count", &[("count", &ws.scene.tiles.len())]));
    let mut clicked = None;
    for entity in ws.scene.entities.iter().rev() {
        let text = format!("{}  ·  {}", entity.name, game_ui::kind_label(entity));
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

fn inspector(
    ui: &mut egui::Ui,
    ws: &mut Workspace3d,
    brush: &mut Brush,
    show: library::ShowLook,
    pick_path: &mut Option<u64>,
) {
    if ws.current.is_none() {
        ui.strong(t("inspector"));
        ui.weak(t("nothing_selected"));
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
    let items = ws.scene.items();
    let languages = ws.startup.settings.languages.clone();
    let scenes = ws.scenes.clone();
    let current = ws.current.clone().unwrap_or_default();
    let here = ws.scene.arrival_names();
    let entity = ws.scene.get_mut(id).expect("selected entity exists");
    ui.strong(format!("{} #{}", game_ui::kind_label(entity), entity.id));
    ui.add_space(4.0);
    egui::Grid::new("inspector3d")
        .num_columns(2)
        .spacing([10.0, 6.0])
        .show(ui, |ui| {
            ui.label(t("name"));
            ui.text_edit_singleline(&mut entity.name);
            ui.end_row();

            if !matches!(entity.kind, EntityKind::Player(_)) && entity.role.is_none() {
                ui.label(t("type"));
                let mut solid = entity.kind == EntityKind::Block;
                egui::ComboBox::from_id_salt("kind3d")
                    .selected_text(i18n::kind(&entity.kind))
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut solid, true, t("block_solid"));
                        ui.selectable_value(&mut solid, false, t("decor_no_collision"));
                    });
                entity.kind = if solid {
                    EntityKind::Block
                } else {
                    EntityKind::Decor
                };
                ui.end_row();
            }

            ui.label(t("position"));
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

            ui.label(t("size"));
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

            if entity.character.is_none() && !entity.is_area() {
                ui.label(t("color"));
                shared::color_edit(ui, &mut entity.color);
                ui.end_row();
            }

            game_ui::role_rows(
                ui,
                entity,
                pick_path,
                &game_ui::RoleContext {
                    items: &items,
                    languages: &languages,
                    scenes: &scenes,
                    current: &current,
                    here: &here,
                    project: &ws.project,
                },
            );

            if let EntityKind::Player(settings) = &mut entity.kind {
                ui.label(t("speed"));
                ui.add(
                    egui::DragValue::new(&mut settings.speed)
                        .speed(0.1)
                        .range(0.0..=50.0),
                );
                ui.end_row();
                ui.label(t("jump_speed"));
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
    motion_ui::entity_slots(ui, ws);
    ui.add_space(8.0);
    ui.horizontal_wrapped(|ui| {
        if ui.button(t("duplicate")).on_hover_text("Ctrl+D").clicked() {
            ws.duplicate_selected();
        }
        if ui
            .button(t("delete"))
            .on_hover_text(t("delete_key"))
            .clicked()
        {
            ws.delete_selected();
        }
    });
    ui.weak(t("arrows_move_page_up_down_change_height"));
}

fn brush_settings(ui: &mut egui::Ui, brush: &mut Brush) {
    ui.strong(t("brush"));
    egui::Grid::new("brush")
        .num_columns(2)
        .spacing([10.0, 6.0])
        .show(ui, |ui| {
            ui.label(t("material"));
            ui.horizontal_wrapped(|ui| {
                for material in TileMaterial::ALL {
                    let [r, g, b] = material.color();
                    let fill = egui::Color32::from_rgb(
                        (r * 255.0) as u8,
                        (g * 255.0) as u8,
                        (b * 255.0) as u8,
                    );
                    let selected = brush.material == material;
                    let button = egui::Button::new(i18n::material(material))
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
            ui.label(t("height"));
            ui.add(egui::DragValue::new(&mut brush.height).range(-4..=MAX_TILE_HEIGHT));
            ui.end_row();
        });
}

fn scene_settings(ui: &mut egui::Ui, ws: &mut Workspace3d) {
    ui.strong(t("scene"));
    ui.add_space(4.0);
    let scene = &mut ws.scene;
    egui::Grid::new("scene3d")
        .num_columns(2)
        .spacing([10.0, 6.0])
        .show(ui, |ui| {
            ui.label(t("gravity"));
            ui.add(
                egui::DragValue::new(&mut scene.gravity)
                    .speed(0.5)
                    .range(0.0..=200.0),
            );
            ui.end_row();
            ui.label(t("background"));
            shared::color_edit(ui, &mut scene.background);
            ui.end_row();
            ui.label(t("movement"));
            egui::ComboBox::from_id_salt("movement")
                .selected_text(i18n::movement(scene.movement))
                .show_ui(ui, |ui| {
                    for movement in Movement::ALL {
                        ui.selectable_value(
                            &mut scene.movement,
                            movement,
                            i18n::movement(movement),
                        );
                    }
                });
            ui.end_row();
        });
    ui.add_space(8.0);
    game_ui::rules_section(ui, &mut ws.scene);
    ui.add_space(8.0);
    ui.weak(t("select_an_entity_to_edit_it"));
    ui.weak(t("q_and_e_rotate_the_view_middle_or_right"));
}
