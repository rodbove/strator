use bevy_egui::egui;
use strator_project::{
    Carry, Door, DoorUse, Entity3d, EntityKind, GameLanguage, Goal, Message, Project, RivalMove,
    Role, Scene3d,
};

use crate::i18n::t;

pub fn kind_label(entity: &Entity3d) -> String {
    match &entity.role {
        Some(Role::Pickup(_)) => t("pickup"),
        Some(Role::Rival(_)) => t("rival"),
        Some(Role::Trigger(_)) => t("trigger"),
        Some(Role::Door(_)) => t("door"),
        Some(Role::Arrival) => t("arrival"),
        None => crate::i18n::kind(&entity.kind),
    }
}

fn goal_kind(goal: &Goal) -> usize {
    match goal {
        Goal::Collect { .. } => 0,
        Goal::Reach { .. } => 1,
        Goal::Survive { .. } => 2,
    }
}

pub fn rules_section(ui: &mut egui::Ui, scene: &mut Scene3d) {
    let items = scene.items();
    let targets: Vec<(u64, String)> = scene
        .entities
        .iter()
        .filter(|e| !matches!(e.kind, EntityKind::Player(_)))
        .map(|e| (e.id, e.name.clone()))
        .collect();
    let rules = &mut scene.rules;
    egui::CollapsingHeader::new(t("game_rules"))
        .default_open(true)
        .show(ui, |ui| {
            egui::Grid::new("game_rules")
                .num_columns(2)
                .spacing([10.0, 6.0])
                .show(ui, |ui| {
                    ui.label(t("health")).on_hover_text(t("health_hint"));
                    ui.add(egui::DragValue::new(&mut rules.health).range(0..=20));
                    ui.end_row();
                    ui.label(t("time_limit"))
                        .on_hover_text(t("time_limit_hint"));
                    ui.add(
                        egui::DragValue::new(&mut rules.time_limit)
                            .range(0.0..=3600.0)
                            .speed(1.0)
                            .suffix(" s"),
                    );
                    ui.end_row();
                });
            ui.label(t("goals")).on_hover_text(t("goals_hint"));
            let mut removed = None;
            for (index, goal) in rules.goals.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    let kinds = [
                        t("goal_kind_collect"),
                        t("goal_kind_reach"),
                        t("goal_kind_survive"),
                    ];
                    let mut kind = goal_kind(goal);
                    egui::ComboBox::from_id_salt(("goal_kind", index))
                        .width(90.0)
                        .selected_text(kinds[kind].clone())
                        .show_ui(ui, |ui| {
                            for (k, label) in kinds.iter().enumerate() {
                                ui.selectable_value(&mut kind, k, label);
                            }
                        });
                    if kind != goal_kind(goal) {
                        *goal = new_goal(kind, &items, &targets);
                    }
                    match goal {
                        Goal::Collect { item, count } => {
                            ui.add(egui::DragValue::new(count).range(1..=999));
                            ui.add(egui::TextEdit::singleline(item).desired_width(90.0));
                            if !items.is_empty() {
                                ui.menu_button("▼", |ui| {
                                    for name in &items {
                                        if ui.button(name).clicked() {
                                            *item = name.clone();
                                            ui.close();
                                        }
                                    }
                                });
                            }
                        }
                        Goal::Reach { target } => {
                            let shown = targets
                                .iter()
                                .find(|(id, _)| id == target)
                                .map_or_else(|| "?".to_string(), |(_, name)| name.clone());
                            egui::ComboBox::from_id_salt(("goal_target", index))
                                .selected_text(shown)
                                .show_ui(ui, |ui| {
                                    for (id, name) in &targets {
                                        ui.selectable_value(target, *id, format!("{name} #{id}"));
                                    }
                                });
                        }
                        Goal::Survive { seconds } => {
                            ui.add(
                                egui::DragValue::new(seconds)
                                    .range(1.0..=3600.0)
                                    .speed(1.0)
                                    .suffix(" s"),
                            );
                        }
                    }
                    if ui.small_button("x").clicked() {
                        removed = Some(index);
                    }
                });
            }
            if let Some(index) = removed {
                rules.goals.remove(index);
            }
            if ui.button(t("add_goal")).clicked() {
                rules.goals.push(new_goal(0, &items, &targets));
            }
            if rules.goals.is_empty() {
                ui.weak(t("no_goals"));
            }
        });
}

fn new_goal(kind: usize, items: &[String], targets: &[(u64, String)]) -> Goal {
    match kind {
        0 => Goal::Collect {
            item: items.first().cloned().unwrap_or_else(|| "Supplies".into()),
            count: 1,
        },
        1 => Goal::Reach {
            target: targets.first().map_or(0, |(id, _)| *id),
        },
        _ => Goal::Survive { seconds: 60.0 },
    }
}

fn move_label(moves: RivalMove) -> String {
    match moves {
        RivalMove::Stand => t("rival_stand"),
        RivalMove::Wander => t("rival_wander"),
        RivalMove::Patrol => t("rival_patrol"),
    }
}

pub fn message_rows(
    ui: &mut egui::Ui,
    message: &mut Message,
    languages: &[GameLanguage],
    with_pause: bool,
) {
    ui.label(t("speaker")).on_hover_text(t("speaker_hint"));
    ui.add(egui::TextEdit::singleline(&mut message.speaker).desired_width(160.0));
    ui.end_row();
    ui.label(t("story_text"));
    ui.add(
        egui::TextEdit::multiline(&mut message.text)
            .desired_rows(3)
            .desired_width(200.0),
    );
    ui.end_row();
    for language in languages.iter().skip(1) {
        ui.label(format!("{} ({})", t("story_text"), language.name));
        let text = message
            .translations
            .entry(language.code.clone())
            .or_default();
        ui.add(
            egui::TextEdit::multiline(text)
                .desired_rows(2)
                .desired_width(200.0)
                .hint_text(message.text.as_str()),
        );
        ui.end_row();
    }
    message
        .translations
        .retain(|_, text| !text.trim().is_empty());
    if with_pause {
        ui.label(t("pause_game"))
            .on_hover_text(t("pause_game_hint"));
        ui.checkbox(&mut message.pause, "");
        ui.end_row();
    }
}

pub struct RoleContext<'a> {
    pub items: &'a [String],
    pub languages: &'a [GameLanguage],
    pub scenes: &'a [String],
    pub current: &'a str,
    pub here: &'a [String],
    pub project: &'a Project,
}

impl RoleContext<'_> {
    fn arrivals(&self, scene: &str) -> Vec<String> {
        if scene == self.current {
            return self.here.to_vec();
        }
        self.project
            .load_scene::<Scene3d>(scene)
            .map(|s| s.arrival_names())
            .unwrap_or_default()
    }
}

fn use_label(use_by: DoorUse) -> String {
    match use_by {
        DoorUse::Walk => t("door_walk"),
        DoorUse::Key => t("door_key"),
    }
}

fn carry_label(carry: Carry) -> String {
    match carry {
        Carry::All => t("carry_all"),
        Carry::Player => t("carry_player"),
        Carry::Nothing => t("carry_nothing"),
    }
}

fn door_rows(ui: &mut egui::Ui, id: u64, door: &mut Door, context: &RoleContext) {
    ui.label(t("door_scene"))
        .on_hover_text(t("door_scene_hint"));
    ui.vertical(|ui| {
        egui::ComboBox::from_id_salt(("door_scene", id))
            .selected_text(door.scene.clone())
            .show_ui(ui, |ui| {
                for scene in context.scenes {
                    ui.selectable_value(&mut door.scene, scene.clone(), scene);
                }
            });
        if !context.scenes.contains(&door.scene) {
            ui.colored_label(ui.visuals().warn_fg_color, t("door_scene_missing"));
        }
    });
    ui.end_row();
    ui.label(t("door_arrival"))
        .on_hover_text(t("door_arrival_hint"));
    ui.horizontal(|ui| {
        ui.add(
            egui::TextEdit::singleline(&mut door.arrival)
                .desired_width(110.0)
                .hint_text(t("door_arrival_start")),
        );
        ui.menu_button("▼", |ui| {
            let names = context.arrivals(&door.scene);
            if ui.button(t("door_arrival_start")).clicked() {
                door.arrival.clear();
                ui.close();
            }
            for name in names {
                if ui.button(&name).clicked() {
                    door.arrival = name;
                    ui.close();
                }
            }
        });
    });
    ui.end_row();
    ui.label(t("door_use")).on_hover_text(t("door_use_hint"));
    egui::ComboBox::from_id_salt(("door_use", id))
        .selected_text(use_label(door.use_by))
        .show_ui(ui, |ui| {
            for option in DoorUse::ALL {
                ui.selectable_value(&mut door.use_by, option, use_label(option));
            }
        });
    ui.end_row();
    ui.label(t("door_carry"))
        .on_hover_text(t("door_carry_hint"));
    egui::ComboBox::from_id_salt(("door_carry", id))
        .selected_text(carry_label(door.carry))
        .show_ui(ui, |ui| {
            for option in Carry::ALL {
                ui.selectable_value(&mut door.carry, option, carry_label(option));
            }
        });
    ui.end_row();
}

pub fn role_rows(
    ui: &mut egui::Ui,
    entity: &mut Entity3d,
    pick_path: &mut Option<u64>,
    context: &RoleContext,
) {
    let (items, languages) = (context.items, context.languages);
    let id = entity.id;
    let Some(role) = &mut entity.role else { return };
    match role {
        Role::Door(door) => door_rows(ui, id, door, context),
        Role::Arrival => {
            ui.label("");
            ui.weak(t("arrival_hint"));
            ui.end_row();
        }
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
            ui.label(t("heal")).on_hover_text(t("heal_hint"));
            ui.add(egui::DragValue::new(&mut pickup.heal).range(0..=99));
            ui.end_row();
            ui.label(t("pickup_message"))
                .on_hover_text(t("pickup_message_hint"));
            ui.end_row();
            message_rows(ui, &mut pickup.message, languages, true);
        }
        Role::Trigger(trigger) => {
            message_rows(ui, &mut trigger.message, languages, true);
            ui.label(t("trigger_once"))
                .on_hover_text(t("trigger_once_hint"));
            ui.checkbox(&mut trigger.once, "");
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
            ui.label(t("damage")).on_hover_text(t("damage_hint"));
            ui.add(egui::DragValue::new(&mut rival.damage).range(0..=99));
            ui.end_row();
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
