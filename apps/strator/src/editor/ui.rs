use std::collections::HashMap;

use bevy::prelude::*;
use bevy_egui::{EguiContexts, EguiPrimaryContextPass, EguiTextureHandle, egui};
use strator_library::character::CharacterLook;
use strator_project::{Entity2d, EntityKind, ProjectKind};

use super::canvas::{self, Canvas};
use super::global;
use super::library::{self, LibraryAction, Previews};
use super::startup;
use super::{Tool, Workspace};
use crate::AppState;
use crate::i18n::{self, t, tf};
use crate::images::Visuals;
use crate::view::{self, UiArea, ViewCamera};
use crate::workspace::{self, Dialog, SceneDoc};

const THUMB: f32 = 28.0;

#[derive(Default)]
struct Requests {
    play: bool,
    close: bool,
    import: bool,
    place: Option<String>,
    delete_asset: Option<String>,
}

pub fn plugin(app: &mut App) {
    app.add_systems(
        EguiPrimaryContextPass,
        editor_ui
            .run_if(in_state(AppState::Editor))
            .run_if(resource_exists::<Workspace>),
    );
}

#[allow(clippy::too_many_arguments)]
fn editor_ui(
    mut contexts: EguiContexts,
    mut workspace: ResMut<Workspace>,
    mut area: ResMut<UiArea>,
    mut visuals: Visuals,
    mut canvas: ResMut<Canvas>,
    mut next: ResMut<NextState<AppState>>,
    mut commands: Commands,
    view: Res<ViewCamera>,
) -> Result {
    let ws = &mut *workspace;
    let mut thumbs = HashMap::new();
    for name in &ws.assets {
        if let Some(handle) = visuals.asset(&ws.project, name) {
            let size = visuals
                .images
                .get(&handle)
                .map_or(Vec2::ONE, |i| i.size_f32());
            let id = contexts.add_image(EguiTextureHandle::Strong(handle));
            thumbs.insert(name.clone(), (id, size));
        }
    }
    let mut previews = Previews::new();
    for look in library::wanted_previews(ws) {
        let handle = visuals.character_sheet(&look);
        previews.insert(look, contexts.add_image(EguiTextureHandle::Strong(handle)));
    }

    let ctx = contexts.ctx_mut()?;
    let mut root = view::root_ui(ctx);
    let mut requests = Requests::default();

    top_bar(&mut root, ws, &mut requests);
    status_bar(&mut root, ws, &canvas, &view);

    let mut action = None;
    egui::Panel::left("project")
        .default_size(260.0)
        .resizable(true)
        .show(&mut root, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                scenes_section(ui, ws);
                ui.separator();
                action = entities_section(ui, ws, &view);
                ui.separator();
                library_section(ui, ws, &thumbs, &mut requests);
            });
        });
    let show = |ui: &mut egui::Ui, look: &CharacterLook, height: f32| {
        library::sprite_preview(ui, &previews, look, height)
    };
    egui::Panel::right("inspector")
        .default_size(280.0)
        .resizable(true)
        .show(&mut root, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                if ws.startup_edit.is_some() {
                    startup::inspector(ui, ws);
                } else {
                    inspector(ui, ws, &show);
                }
            });
        });
    let mut startup_requests = startup::StartupRequests::default();
    let viewport = if ws.startup_edit.is_some() {
        let rect = root.available_rect_before_wrap();
        let mut child = root.new_child(egui::UiBuilder::new().max_rect(rect));
        startup::view(&mut child, ws, &thumbs, &mut startup_requests);
        startup::shortcuts(ctx, ws);
        None
    } else {
        Some(root.available_rect_before_wrap())
    };
    if startup_requests.import {
        startup::import_images(ws, &mut visuals.cache);
        canvas::refresh(&mut canvas);
    }

    if ws.library_open
        && let Some(found) = library::window(ctx, ws, &show, &mut |_, _| {})
    {
        action = Some(found);
    }
    if let Some(global::GlobalAction::ImportAsset(name)) = global::window(ctx, ws, false, true) {
        ws.import_asset_from_shared(&name, &mut visuals.cache);
        canvas::refresh(&mut canvas);
    }
    if let Some(LibraryAction::AddToScene { name, look, .. }) = action {
        let mut entity = Entity2d::npc(ws.snap_value(view.center), look);
        entity.name = name;
        ws.add_entity(entity);
    }
    if let Some(name) = dialogs(ctx, ws) {
        requests.delete_asset = Some(name);
    }
    view::finish_ui(&mut area, ctx, viewport);
    area.modal_open = ws.dialog.is_some();

    if requests.import
        && let Some(files) = rfd::FileDialog::new()
            .add_filter(t("images"), &["png", "jpg", "jpeg"])
            .pick_files()
    {
        ws.import_assets(&files, &mut visuals.cache);
        canvas::refresh(&mut canvas);
    }
    if let Some(name) = requests.place {
        let size = visuals
            .asset_size(&ws.project, &name)
            .unwrap_or(Vec2::splat(64.0));
        let position = ws.snap_value(view.center);
        ws.add_entity(Entity2d::decor(position, size, Some(name)));
    }
    if let Some(name) = requests.delete_asset {
        ws.delete_asset(&name, &mut visuals.cache);
        canvas::refresh(&mut canvas);
    }
    if requests.play {
        if ws.current.is_some() {
            crate::intro::begin(ws, &mut commands, &mut next);
        } else {
            ws.error(t("create_or_open_a_scene_first"));
        }
    }
    if requests.close {
        ws.save_if_dirty();
        commands.remove_resource::<Workspace>();
        visuals.cache.clear();
        next.set(AppState::Launcher);
    }
    Ok(())
}

fn top_bar(root: &mut egui::Ui, ws: &mut Workspace, requests: &mut Requests) {
    egui::Panel::top("toolbar").show(root, |ui| {
        ui.horizontal(|ui| {
            ui.strong(ws.project.name());
            ui.weak(ws.project.kind().label());
            if ws.project.kind() != ProjectKind::TwoD {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(t("close_project")).clicked() {
                        requests.close = true;
                    }
                });
                return;
            }
            ui.separator();
            let title = match &ws.current {
                Some(name) if ws.dirty() => format!("{name} *"),
                Some(name) => name.clone(),
                None => t("no_scene"),
            };
            ui.label(title);
            ui.separator();
            let has_scene = ws.current.is_some();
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
                ui.selectable_value(&mut ws.tool, Tool::Select, t("select"))
                    .on_hover_text(t("v_select_move_and_resize"));
                ui.selectable_value(&mut ws.tool, Tool::Block, t("draw_block"))
                    .on_hover_text(t("b_drag_to_draw_a_solid_block"));
            }
            ui.checkbox(&mut ws.snap, t("snap"));
            ui.separator();
            startup::toggle(ui, ws);
            ui.separator();
            if ui
                .add_enabled(has_scene, egui::Button::new(t("play")))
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

fn status_bar(root: &mut egui::Ui, ws: &Workspace, canvas: &Canvas, view: &ViewCamera) {
    egui::Panel::bottom("status").show(root, |ui| {
        ui.horizontal(|ui| {
            if let Some(status) = &ws.status {
                if status.error {
                    ui.colored_label(ui.visuals().error_fg_color, &status.text);
                } else {
                    ui.label(&status.text);
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.monospace(format!("{:.0}%", view.zoom * 100.0));
                if let Some(c) = canvas.cursor {
                    ui.monospace(format!("x {:.0}  y {:.0}", c.x, c.y));
                }
            });
        });
    });
}

pub(crate) fn scenes_section<S: SceneDoc>(ui: &mut egui::Ui, ws: &mut workspace::Workspace<S>) {
    ui.horizontal(|ui| {
        ui.strong(t("scenes"));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.small_button(t("add_new")).clicked() {
                ws.dialog = Some(Dialog::NewScene {
                    name: String::new(),
                    error: None,
                });
            }
        });
    });
    if ws.scenes.is_empty() {
        ui.weak(t("no_scenes_add_one_to_start"));
    }
    let start = ws.project.manifest.start_scene.clone();
    for name in ws.scenes.clone() {
        let current = ws.current.as_deref() == Some(name.as_str());
        let label = if start.as_deref() == Some(name.as_str()) {
            tf("scene_start", &[("name", &name)])
        } else {
            name.clone()
        };
        let response = ui.selectable_label(current, label);
        if response.clicked() {
            ws.open_scene(&name);
        }
        response.context_menu(|ui| {
            if ui.button(t("rename")).clicked() {
                ws.dialog = Some(Dialog::RenameScene {
                    from: name.clone(),
                    name: name.clone(),
                    error: None,
                });
                ui.close();
            }
            if ui.button(t("set_as_start_scene")).clicked() {
                ws.set_start_scene(&name);
                ui.close();
            }
            if ui.button(t("delete")).clicked() {
                ws.dialog = Some(Dialog::DeleteScene { name: name.clone() });
                ui.close();
            }
        });
    }
}

fn entities_section(
    ui: &mut egui::Ui,
    ws: &mut Workspace,
    view: &ViewCamera,
) -> Option<LibraryAction> {
    let mut action = None;
    let open = ws.current.is_some();
    library::section_title(ui, &t("entities"), |ui| {
        ui.add_enabled_ui(open, |ui| {
            ui.menu_button("+", |ui| {
                let grid = ws.scene.grid.max(8.0);
                let center = ws.snap_value(view.center);
                if ui.button(t("block")).clicked() {
                    ws.add_entity(Entity2d::block(center, Vec2::new(grid * 4.0, grid)));
                    ui.close();
                }
                if ui.button(t("decor")).clicked() {
                    ws.add_entity(Entity2d::decor(center, Vec2::splat(grid * 2.0), None));
                    ui.close();
                }
                let has_player = ws.scene.player().is_some();
                if ui
                    .add_enabled(!has_player, egui::Button::new(t("player")))
                    .clicked()
                {
                    ws.add_entity(Entity2d::player(center));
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
    if ws.scene.entities.is_empty() {
        ui.weak(t("empty_scene"));
    }
    let mut clicked = None;
    for entity in ws.scene.entities.iter().rev() {
        let text = format!("{}  ·  {}", entity.name, i18n::kind(&entity.kind));
        if ui
            .selectable_label(ws.selected == Some(entity.id), text)
            .clicked()
        {
            clicked = Some(entity.id);
        }
    }
    if clicked.is_some() {
        ws.selected = clicked;
    }
    action
}

fn assets_section(
    ui: &mut egui::Ui,
    ws: &mut Workspace,
    thumbs: &HashMap<String, (egui::TextureId, Vec2)>,
    requests: &mut Requests,
) {
    library::subsection_title(ui, &t("assets"), |ui| {
        if ui
            .small_button("+")
            .on_hover_text(t("import_images"))
            .clicked()
        {
            requests.import = true;
        }
    });
    if ws.assets.is_empty() {
        ui.weak(t("no_assets_import_images_or_drop_files_on"));
    }
    for name in ws.assets.clone() {
        ui.horizontal(|ui| {
            match thumbs.get(&name) {
                Some((id, size)) => {
                    let fit = THUMB / size.max_element().max(1.0);
                    let shown = egui::vec2(size.x * fit, size.y * fit);
                    ui.add_sized(
                        [THUMB, THUMB],
                        egui::Image::new(egui::load::SizedTexture::new(*id, shown)),
                    );
                }
                None => {
                    ui.add_sized([THUMB, THUMB], egui::Label::new("?"));
                }
            }
            ui.label(&name);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .small_button("x")
                    .on_hover_text(t("delete_asset"))
                    .clicked()
                {
                    ws.dialog = Some(Dialog::DeleteAsset { name: name.clone() });
                }
                if ui
                    .small_button(t("export"))
                    .on_hover_text(t("export_hint"))
                    .clicked()
                {
                    ws.export_asset(&name);
                }
                let can_place = ws.current.is_some();
                if ui
                    .add_enabled(can_place, egui::Button::new(t("place")).small())
                    .on_hover_text(t("add_to_the_scene_as_decor"))
                    .clicked()
                {
                    requests.place = Some(name.clone());
                }
            });
        });
    }
}

fn library_section(
    ui: &mut egui::Ui,
    ws: &mut Workspace,
    thumbs: &HashMap<String, (egui::TextureId, Vec2)>,
    requests: &mut Requests,
) {
    library::section_title(ui, &t("library"), |ui| library::shared_button(ui, ws));
    library::characters_section(ui, ws);
    ui.add_space(6.0);
    assets_section(ui, ws, thumbs, requests);
}

fn inspector(ui: &mut egui::Ui, ws: &mut Workspace, show: library::ShowLook) {
    if ws.current.is_none() {
        ui.strong(t("inspector"));
        ui.weak(t("nothing_selected"));
        return;
    }
    let assets = ws.assets.clone();
    let Some(id) = ws.selected.filter(|id| ws.scene.get(*id).is_some()) else {
        scene_settings(ui, ws);
        return;
    };
    let mut action = None;
    let entity = ws.scene.get_mut(id).expect("selected entity exists");
    ui.strong(format!("{} #{}", i18n::kind(&entity.kind), entity.id));
    ui.add_space(4.0);
    egui::Grid::new("inspector")
        .num_columns(2)
        .spacing([10.0, 6.0])
        .show(ui, |ui| {
            ui.label(t("name"));
            ui.text_edit_singleline(&mut entity.name);
            ui.end_row();

            if !matches!(entity.kind, EntityKind::Player(_)) {
                ui.label(t("type"));
                let mut solid = entity.kind == EntityKind::Block;
                egui::ComboBox::from_id_salt("kind")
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
                ui.add(
                    egui::DragValue::new(&mut entity.position.x)
                        .prefix("x ")
                        .speed(1.0),
                );
                ui.add(
                    egui::DragValue::new(&mut entity.position.y)
                        .prefix("y ")
                        .speed(1.0),
                );
            });
            ui.end_row();

            ui.label(t("size"));
            ui.horizontal(|ui| {
                ui.add(
                    egui::DragValue::new(&mut entity.size.x)
                        .prefix("w ")
                        .speed(1.0)
                        .range(1.0..=100_000.0),
                );
                ui.add(
                    egui::DragValue::new(&mut entity.size.y)
                        .prefix("h ")
                        .speed(1.0)
                        .range(1.0..=100_000.0),
                );
            });
            ui.end_row();

            ui.label(if entity.sprite.is_some() {
                t("tint")
            } else {
                t("color")
            });
            color_edit(ui, &mut entity.color);
            ui.end_row();

            ui.label(t("sprite"));
            egui::ComboBox::from_id_salt("sprite")
                .selected_text(entity.sprite.clone().unwrap_or_else(|| t("none")))
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut entity.sprite, None, t("none"));
                    for name in &assets {
                        ui.selectable_value(&mut entity.sprite, Some(name.clone()), name);
                    }
                });
            ui.end_row();

            if let EntityKind::Player(settings) = &mut entity.kind {
                ui.label(t("speed"));
                ui.add(
                    egui::DragValue::new(&mut settings.speed)
                        .speed(5.0)
                        .range(0.0..=5000.0),
                );
                ui.end_row();
                ui.label(t("jump_speed"));
                ui.add(
                    egui::DragValue::new(&mut settings.jump_speed)
                        .speed(5.0)
                        .range(0.0..=10_000.0),
                );
                ui.end_row();
            }
        });
    ui.add_space(8.0);
    library::inspector_section(ui, ws, show);
    ui.add_space(8.0);
    ui.horizontal_wrapped(|ui| {
        if ui.button(t("duplicate")).on_hover_text("Ctrl+D").clicked() {
            action = Some(EntityAction::Duplicate);
        }
        if ui.button(t("to_front")).clicked() {
            action = Some(EntityAction::Front);
        }
        if ui.button(t("to_back")).clicked() {
            action = Some(EntityAction::Back);
        }
        if ui
            .button(t("delete"))
            .on_hover_text(t("delete_key"))
            .clicked()
        {
            action = Some(EntityAction::Delete);
        }
    });
    match action {
        Some(EntityAction::Duplicate) => ws.duplicate_selected(),
        Some(EntityAction::Front) => ws.reorder_selected(true),
        Some(EntityAction::Back) => ws.reorder_selected(false),
        Some(EntityAction::Delete) => ws.delete_selected(),
        None => {}
    }
}

enum EntityAction {
    Duplicate,
    Front,
    Back,
    Delete,
}

fn scene_settings(ui: &mut egui::Ui, ws: &mut Workspace) {
    ui.strong(t("scene"));
    ui.add_space(4.0);
    let scene = &mut ws.scene;
    egui::Grid::new("scene")
        .num_columns(2)
        .spacing([10.0, 6.0])
        .show(ui, |ui| {
            ui.label(t("gravity"));
            ui.add(
                egui::DragValue::new(&mut scene.gravity)
                    .speed(10.0)
                    .range(0.0..=20_000.0),
            );
            ui.end_row();
            ui.label(t("background"));
            color_edit(ui, &mut scene.background);
            ui.end_row();
            ui.label(t("grid"));
            ui.add(
                egui::DragValue::new(&mut scene.grid)
                    .speed(1.0)
                    .range(1.0..=512.0),
            );
            ui.end_row();
        });
    ui.add_space(8.0);
    ui.weak(t("select_an_entity_to_edit_it"));
}

pub(crate) fn dialogs<S: SceneDoc>(
    ctx: &egui::Context,
    ws: &mut workspace::Workspace<S>,
) -> Option<String> {
    let dialog = ws.dialog.clone()?;
    let mut result = None;
    let mut delete_asset = None;
    let response = egui::Modal::new(egui::Id::new("dialog")).show(ctx, |ui| {
        ui.set_width(320.0);
        match dialog {
            Dialog::NewScene { mut name, error } => {
                ui.heading(t("new_scene"));
                let edit = ui.text_edit_singleline(&mut name);
                edit.request_focus();
                if let Some(e) = &error {
                    ui.colored_label(ui.visuals().error_fg_color, e);
                }
                let enter = ui.input(|i| i.key_pressed(egui::Key::Enter));
                ui.horizontal(|ui| {
                    if ui.button(t("create")).clicked() || enter {
                        result = Some(match ws.create_scene(&name) {
                            Ok(()) => None,
                            Err(e) => Some(Dialog::NewScene {
                                name: name.clone(),
                                error: Some(e.to_string()),
                            }),
                        });
                    } else if ui.button(t("cancel")).clicked() {
                        result = Some(None);
                    }
                });
                if result.is_none() {
                    result = Some(Some(Dialog::NewScene { name, error }));
                }
            }
            Dialog::RenameScene {
                from,
                mut name,
                error,
            } => {
                ui.heading(tf("rename_scene", &[("name", &from)]));
                let edit = ui.text_edit_singleline(&mut name);
                edit.request_focus();
                if let Some(e) = &error {
                    ui.colored_label(ui.visuals().error_fg_color, e);
                }
                let enter = ui.input(|i| i.key_pressed(egui::Key::Enter));
                ui.horizontal(|ui| {
                    if ui.button(t("rename")).clicked() || enter {
                        result = Some(match ws.rename_scene(&from, &name) {
                            Ok(()) => None,
                            Err(e) => Some(Dialog::RenameScene {
                                from: from.clone(),
                                name: name.clone(),
                                error: Some(e.to_string()),
                            }),
                        });
                    } else if ui.button(t("cancel")).clicked() {
                        result = Some(None);
                    }
                });
                if result.is_none() {
                    result = Some(Some(Dialog::RenameScene { from, name, error }));
                }
            }
            Dialog::DeleteScene { name } => {
                ui.heading(t("delete_scene"));
                ui.label(tf("delete_scene_confirm", &[("name", &name)]));
                ui.horizontal(|ui| {
                    if ui.button(t("delete")).clicked() {
                        ws.delete_scene(&name);
                        result = Some(None);
                    } else if ui.button(t("cancel")).clicked() {
                        result = Some(None);
                    }
                });
            }
            Dialog::DeleteAsset { name } => {
                ui.heading(t("delete_asset"));
                ui.label(tf("delete_asset_confirm", &[("name", &name)]));
                if ws.scene.uses_sprite(&name) {
                    ui.label(t("asset_in_use"));
                }
                ui.horizontal(|ui| {
                    if ui.button(t("delete")).clicked() {
                        delete_asset = Some(name.clone());
                        result = Some(None);
                    } else if ui.button(t("cancel")).clicked() {
                        result = Some(None);
                    }
                });
            }
        }
    });
    if response.should_close() {
        result = Some(None);
    }
    if let Some(next) = result {
        ws.dialog = next;
    }
    delete_asset
}

pub(crate) fn color_edit(ui: &mut egui::Ui, color: &mut [f32; 3]) {
    let [r, g, b] = *color;
    let linear = Color::srgb(r, g, b).to_linear();
    let mut edited = [linear.red, linear.green, linear.blue];
    if ui.color_edit_button_rgb(&mut edited).changed() {
        let [r, g, b] = edited;
        let srgb = Srgba::from(LinearRgba::rgb(r, g, b));
        *color = [srgb.red, srgb.green, srgb.blue];
    }
}
