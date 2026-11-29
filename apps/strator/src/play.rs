use bevy::prelude::*;
use bevy_egui::{EguiContexts, EguiPrimaryContextPass, egui};
use strator_library::character::Animation;
use strator_physics2d::{Aabb, Body, Input, Params};
use strator_project::{EntityKind, Scene2d};

use crate::AppState;
use crate::editor::Workspace;
use crate::i18n::{t, tf};
use crate::images::{self, Visuals};
use crate::intro::{PlayChoice, chosen_scene};
use crate::view::{self, UiArea, ViewCamera};

const MAX_DT: f32 = 1.0 / 30.0;
const FALL_MARGIN: f32 = 2000.0;

#[derive(Component)]
struct PlayEntity;

#[derive(Component)]
struct Player {
    body: Body,
    params: Params,
    spawn: Vec2,
    character: bool,
    animation: Animation,
    time: f32,
}

#[derive(Component)]
struct IdleCharacter {
    time: f32,
}

#[derive(Resource)]
struct Session {
    scene_name: String,
    solids: Vec<Aabb>,
    kill_y: f32,
    editor_view: ViewCamera,
    has_player: bool,
}

pub fn plugin(app: &mut App) {
    app.add_systems(
        OnEnter(AppState::Play),
        start.run_if(resource_exists::<Workspace>),
    )
    .add_systems(OnExit(AppState::Play), stop)
    .add_systems(
        Update,
        (controls, simulate, animate_idle)
            .chain()
            .run_if(in_state(AppState::Play))
            .run_if(resource_exists::<Session>),
    )
    .add_systems(
        EguiPrimaryContextPass,
        play_ui
            .run_if(in_state(AppState::Play))
            .run_if(resource_exists::<Session>),
    );
}

fn start(
    mut commands: Commands,
    workspace: Res<Workspace>,
    choice: Option<Res<PlayChoice>>,
    mut visuals: Visuals,
    mut view: ResMut<ViewCamera>,
) {
    let (scene_name, loaded) = chosen_scene::<Scene2d>(&workspace, choice.as_deref());
    commands.remove_resource::<PlayChoice>();
    let scene = loaded.as_ref().unwrap_or(&workspace.scene);
    let solids: Vec<Aabb> = scene
        .entities
        .iter()
        .filter(|e| e.kind.is_solid())
        .map(|e| Aabb::new(e.position, e.size))
        .collect();
    let lowest = scene
        .entities
        .iter()
        .map(|e| e.min().y)
        .fold(f32::INFINITY, f32::min);
    let kill_y = if lowest.is_finite() {
        lowest - FALL_MARGIN
    } else {
        -FALL_MARGIN
    };

    let mut has_player = false;
    for (i, entity) in scene.entities.iter().enumerate() {
        let character = entity.character.is_some();
        let center = images::visual_center(entity.position, entity.size, character);
        let mut spawned = commands.spawn((
            visuals.sprite(entity, &workspace.project),
            Transform::from_translation(center.extend(i as f32 * 0.01)),
            PlayEntity,
        ));
        if let EntityKind::Player(settings) = entity.kind {
            has_player = true;
            spawned.insert(Player {
                body: Body::new(entity.position, entity.size),
                params: Params::new(scene.gravity, settings.speed, settings.jump_speed),
                spawn: entity.position,
                character,
                animation: Animation::Idle,
                time: 0.0,
            });
            view.center = entity.position;
        } else if character {
            spawned.insert(IdleCharacter {
                time: i as f32 * 0.37,
            });
        }
    }

    commands.insert_resource(Session {
        scene_name,
        solids,
        kill_y,
        editor_view: *view,
        has_player,
    });
}

fn stop(
    mut commands: Commands,
    session: Option<Res<Session>>,
    mut view: ResMut<ViewCamera>,
    entities: Query<Entity, With<PlayEntity>>,
) {
    for entity in &entities {
        commands.entity(entity).despawn();
    }
    if let Some(session) = session {
        *view = session.editor_view;
    }
    commands.remove_resource::<Session>();
}

fn controls(
    keys: Res<ButtonInput<KeyCode>>,
    mut next: ResMut<NextState<AppState>>,
    mut players: Query<&mut Player>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        next.set(AppState::Editor);
    }
    if keys.just_pressed(KeyCode::KeyR) {
        for mut player in &mut players {
            let size = player.body.aabb.half * 2.0;
            player.body = Body::new(player.spawn, size);
        }
    }
}

fn simulate(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    session: Option<Res<Session>>,
    mut view: ResMut<ViewCamera>,
    mut players: Query<(&mut Player, &mut Transform, &mut Sprite)>,
) {
    let Some(session) = session else { return };
    let dt = time.delta_secs().min(MAX_DT);
    let left = keys.any_pressed([KeyCode::KeyA, KeyCode::ArrowLeft]);
    let right = keys.any_pressed([KeyCode::KeyD, KeyCode::ArrowRight]);
    let jump_keys = [KeyCode::Space, KeyCode::KeyW, KeyCode::ArrowUp];
    let input = Input {
        axis: right as i32 as f32 - left as i32 as f32,
        jump_pressed: keys.any_just_pressed(jump_keys),
        jump_held: keys.any_pressed(jump_keys),
    };

    for (mut player, mut transform, mut sprite) in &mut players {
        let player = &mut *player;
        player.body.step(&session.solids, input, &player.params, dt);
        if player.body.aabb.center.y < session.kill_y {
            player.body = Body::new(player.spawn, player.body.aabb.half * 2.0);
        }
        let position = player.body.aabb.center;
        let size = player.body.aabb.half * 2.0;
        let shown = images::visual_center(position, size, player.character);
        transform.translation.x = shown.x;
        transform.translation.y = shown.y;
        if player.character {
            animate_player(player, &mut sprite, dt);
        }
        let follow = 1.0 - (-8.0 * dt).exp();
        view.center = view.center.lerp(position, follow);
    }
}

fn animate_player(player: &mut Player, sprite: &mut Sprite, dt: f32) {
    let velocity = player.body.velocity;
    let animation = if !player.body.grounded {
        if velocity.y > 0.0 {
            Animation::Jump
        } else {
            Animation::Fall
        }
    } else if velocity.x.abs() > 20.0 {
        Animation::Walk
    } else {
        Animation::Idle
    };
    if animation != player.animation {
        player.animation = animation;
        player.time = 0.0;
    }
    player.time += dt;
    if velocity.x < -1.0 {
        sprite.flip_x = true;
    } else if velocity.x > 1.0 {
        sprite.flip_x = false;
    }
    if let Some(atlas) = &mut sprite.texture_atlas {
        atlas.index = animation.frame_at(player.time) as usize;
    }
}

fn animate_idle(time: Res<Time>, mut characters: Query<(&mut IdleCharacter, &mut Sprite)>) {
    for (mut character, mut sprite) in &mut characters {
        character.time += time.delta_secs();
        if let Some(atlas) = &mut sprite.texture_atlas {
            atlas.index = Animation::Idle.frame_at(character.time) as usize;
        }
    }
}

fn play_ui(
    mut contexts: EguiContexts,
    mut area: ResMut<UiArea>,
    session: Res<Session>,
    mut next: ResMut<NextState<AppState>>,
) -> Result {
    let ctx = contexts.ctx_mut()?;
    let mut root = view::root_ui(ctx);
    egui::Panel::top("play_bar").show(&mut root, |ui| {
        ui.horizontal(|ui| {
            if ui.button(t("stop")).on_hover_text("Esc").clicked() {
                next.set(AppState::Editor);
            }
            ui.separator();
            ui.label(tf("playing_scene", &[("scene", &session.scene_name)]));
            ui.separator();
            if session.has_player {
                ui.weak(t("a_d_or_arrows_move_space_w_up_jump_r"));
            } else {
                ui.colored_label(
                    ui.visuals().warn_fg_color,
                    t("this_scene_has_no_player_add_one_in_the"),
                );
            }
        });
    });
    let viewport = root.available_rect_before_wrap();
    view::finish_ui(&mut area, ctx, Some(viewport));
    area.modal_open = false;
    Ok(())
}
