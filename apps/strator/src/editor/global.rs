use bevy_egui::egui;

use crate::i18n::{t, tf};
use crate::workspace::{SceneDoc, SharedTab, Workspace};

pub enum GlobalAction {
    ImportAsset(String),
}

enum Pick {
    ImportCharacter(u64),
    RemoveCharacter(u64),
    ImportMotion(u64),
    RemoveMotion(u64),
    ImportAsset(String),
    RemoveAsset(String),
}

pub fn window<S: SceneDoc>(
    ctx: &egui::Context,
    ws: &mut Workspace<S>,
    with_motions: bool,
    with_assets: bool,
) -> Option<GlobalAction> {
    if !ws.shared_open {
        return None;
    }
    let mut open = true;
    let mut pick = None;
    let mut tab = ws.shared_tab;
    if (tab == SharedTab::Movements && !with_motions) || (tab == SharedTab::Assets && !with_assets)
    {
        tab = SharedTab::Characters;
    }
    let folder = ws
        .shared
        .as_ref()
        .map(|shared| shared.root().display().to_string());
    egui::Window::new(t("shared_library"))
        .id(egui::Id::new("shared_library"))
        .open(&mut open)
        .default_width(360.0)
        .resizable(true)
        .show(ctx, |ui| {
            ui.weak(t("shared_library_hint"));
            if let Some(folder) = &folder {
                ui.small(tf("shared_library_folder", &[("path", folder)]));
            }
            ui.horizontal(|ui| {
                ui.selectable_value(&mut tab, SharedTab::Characters, t("characters"));
                if with_motions {
                    ui.selectable_value(&mut tab, SharedTab::Movements, t("movements"));
                }
                if with_assets {
                    ui.selectable_value(&mut tab, SharedTab::Assets, t("assets"));
                }
                if ui.small_button(t("refresh")).clicked() {
                    ws.shared_view = None;
                }
            });
            ui.separator();
            let Some(view) = ws.shared_view() else {
                ui.weak(t("no_shared_library"));
                return;
            };
            egui::ScrollArea::vertical()
                .max_height(360.0)
                .show(ui, |ui| match tab {
                    SharedTab::Characters => {
                        if view.characters.characters.is_empty() {
                            ui.weak(t("shared_library_empty"));
                        }
                        for character in &view.characters.characters {
                            row(ui, &character.name, |import| {
                                pick = Some(if import {
                                    Pick::ImportCharacter(character.id)
                                } else {
                                    Pick::RemoveCharacter(character.id)
                                });
                            });
                        }
                    }
                    SharedTab::Movements => {
                        if view.motions.motions.is_empty() {
                            ui.weak(t("shared_library_empty"));
                        }
                        for saved in &view.motions.motions {
                            row(ui, &saved.motion.name, |import| {
                                pick = Some(if import {
                                    Pick::ImportMotion(saved.id)
                                } else {
                                    Pick::RemoveMotion(saved.id)
                                });
                            });
                        }
                    }
                    SharedTab::Assets => {
                        if view.assets.is_empty() {
                            ui.weak(t("shared_library_empty"));
                        }
                        for name in &view.assets {
                            row(ui, name, |import| {
                                pick = Some(if import {
                                    Pick::ImportAsset(name.clone())
                                } else {
                                    Pick::RemoveAsset(name.clone())
                                });
                            });
                        }
                    }
                });
        });
    ws.shared_tab = tab;
    ws.shared_open = open;
    match pick? {
        Pick::ImportCharacter(id) => ws.import_character(id),
        Pick::RemoveCharacter(id) => ws.remove_shared_character(id),
        Pick::ImportMotion(id) => ws.import_motion(id),
        Pick::RemoveMotion(id) => ws.remove_shared_motion(id),
        Pick::ImportAsset(name) => return Some(GlobalAction::ImportAsset(name)),
        Pick::RemoveAsset(name) => ws.remove_shared_asset(&name),
    }
    None
}

fn row(ui: &mut egui::Ui, name: &str, mut picked: impl FnMut(bool)) {
    ui.horizontal(|ui| {
        ui.label(name);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui
                .small_button("x")
                .on_hover_text(t("remove_from_shared"))
                .clicked()
            {
                picked(false);
            }
            if ui.small_button(t("import")).clicked() {
                picked(true);
            }
        });
    });
}
