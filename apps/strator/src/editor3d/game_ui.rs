use bevy_egui::egui;
use strator_project::{Entity3d, RivalMove, Role};

use crate::i18n::t;

pub fn kind_label(entity: &Entity3d) -> String {
    match &entity.role {
        Some(Role::Pickup(_)) => t("pickup"),
        Some(Role::Rival(_)) => t("rival"),
        None => crate::i18n::kind(&entity.kind),
    }
}

fn move_label(moves: RivalMove) -> String {
    match moves {
        RivalMove::Stand => t("rival_stand"),
        RivalMove::Wander => t("rival_wander"),
        RivalMove::Patrol => t("rival_patrol"),
    }
}

pub fn role_rows(
    ui: &mut egui::Ui,
    entity: &mut Entity3d,
    items: &[String],
    pick_path: &mut Option<u64>,
) {
    let id = entity.id;
    let Some(role) = &mut entity.role else { return };
    match role {
        Role::Pickup(pickup) => {
            ui.label(t("item")).on_hover_text(t("item_hint"));
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut pickup.item).desired_width(110.0));
                let others: Vec<&String> = items.iter().filter(|i| **i != pickup.item).collect();
                if !others.is_empty() {
                    ui.menu_button("▼", |ui| {
                        for item in others {
                            if ui.button(item).clicked() {
                                pickup.item = item.clone();
                                ui.close();
                            }
                        }
                    })
                    .response
                    .on_hover_text(t("use_an_item_name"));
                }
            });
            ui.end_row();
            ui.label(t("amount"));
            ui.add(egui::DragValue::new(&mut pickup.amount).range(1..=999));
            ui.end_row();
        }
        Role::Rival(rival) => {
            ui.label(t("rival_moves"));
            egui::ComboBox::from_id_salt("rival_moves")
                .selected_text(move_label(rival.moves))
                .show_ui(ui, |ui| {
                    for moves in RivalMove::ALL {
                        ui.selectable_value(&mut rival.moves, moves, move_label(moves));
                    }
                });
            ui.end_row();
            ui.label(t("speed"));
            ui.add(
                egui::DragValue::new(&mut rival.speed)
                    .range(0.0..=20.0)
                    .speed(0.05),
            );
            ui.end_row();
            if rival.moves == RivalMove::Wander {
                ui.label(t("wander_area"))
                    .on_hover_text(t("wander_area_hint"));
                ui.add(
                    egui::DragValue::new(&mut rival.wander)
                        .range(1..=30)
                        .suffix(" ↔"),
                );
                ui.end_row();
            }
            if rival.moves == RivalMove::Patrol {
                ui.label(t("patrol_points"));
                ui.vertical(|ui| {
                    let mut removed = None;
                    for (index, [x, z]) in rival.path.iter_mut().enumerate() {
                        ui.horizontal(|ui| {
                            ui.label(format!("{}.", index + 1));
                            ui.add(egui::DragValue::new(x).prefix("x "));
                            ui.add(egui::DragValue::new(z).prefix("z "));
                            if ui.small_button("x").clicked() {
                                removed = Some(index);
                            }
                        });
                    }
                    if let Some(index) = removed {
                        rival.path.remove(index);
                    }
                    let picking = *pick_path == Some(id);
                    let label = if picking {
                        t("done_picking")
                    } else {
                        t("pick_points")
                    };
                    if ui
                        .selectable_label(picking, label)
                        .on_hover_text(t("pick_points_hint"))
                        .clicked()
                    {
                        *pick_path = if picking { None } else { Some(id) };
                    }
                });
                ui.end_row();
            }
            ui.label(t("chase_player"));
            ui.checkbox(&mut rival.chase, "");
            ui.end_row();
            if rival.chase {
                ui.label(t("sight")).on_hover_text(t("sight_hint"));
                ui.add(
                    egui::DragValue::new(&mut rival.sight)
                        .range(0.5..=30.0)
                        .speed(0.05),
                );
                ui.end_row();
                ui.label(t("chase_speed"));
                ui.add(
                    egui::DragValue::new(&mut rival.chase_speed)
                        .range(0.0..=20.0)
                        .speed(0.05),
                );
                ui.end_row();
            }
        }
    }
}
