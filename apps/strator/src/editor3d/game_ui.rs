use bevy_egui::egui;
use strator_project::{Entity3d, Role};

use crate::i18n::t;

pub fn kind_label(entity: &Entity3d) -> String {
    match &entity.role {
        Some(Role::Pickup(_)) => t("pickup"),
        None => crate::i18n::kind(&entity.kind),
    }
}

pub fn role_rows(ui: &mut egui::Ui, entity: &mut Entity3d, items: &[String]) {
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
    }
}
