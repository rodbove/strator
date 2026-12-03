use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use bevy_egui::{EguiContexts, EguiPrimaryContextPass, egui};
use strator_library::motion::{MotionSet, Slot};
use strator_physics3d::{Aabb, Body, Grid, Input, Params, find_path};
use strator_project::{EntityKind, Scene3d, TILE_STEP, TileMaterial};

use crate::AppState;
use crate::editor3d::{Workspace3d, pick_point, spawn_scene};
use std::collections::BTreeMap;

use crate::game3d::{
    self, Door3d, Gait, Inventory, Journey, Outcome, Pickup3d, Progress, Rival3d, Story, Target,
    Travel, Trigger3d,
};
use crate::i18n::{t, tf};
use crate::intro::{PlayChoice, chosen_scene};
use crate::iso::{self, IsoCamera, IsoView};
use crate::model::{self, Animator, Palette3d, Rig};
use crate::view::{self, UiArea};

const MAX_DT: f32 = 1.0 / 30.0;
const FALL_MARGIN: f32 = 20.0;
const ARRIVE: f32 = 0.12;
const RUN_FACTOR: f32 = 1.8;
const LAND_AIR_TIME: f32 = 0.25;
const KNOCKBACK: f32 = 5.0;

#[derive(Component)]
struct PlayEntity;

#[derive(Component)]
struct Player3d {
    body: Body,
    params: Params,
    spawn: Vec3,
    size: Vec3,
    yaw: f32,
    route: Vec<Vec2>,
    motions: MotionSet,
    air_time: f32,
    landing: bool,
}

#[derive(Resource)]
struct Session3d {
    scene_name: String,
    solids: Vec<Aabb>,
    grid: Grid,
    kill_y: f32,
    editor_view: IsoView,
    has_player: bool,
    marker: Option<Vec3>,
    inventory: Inventory,
    rules: strator_project::GameRules,
    progress: Progress,
    targets: BTreeMap<u64, Target>,
    end_shown: bool,
    story: Story,
    language: Option<String>,
    door_hint: Option<String>,
    player: Option<strator_project::Entity3d>,
}

#[derive(Component)]
struct PickupExtra {
    id: u64,
    heal: u32,
    message: strator_project::Message,
}

pub fn plugin(app: &mut App) {
    app.add_systems(
        OnEnter(AppState::Play),
        start.run_if(resource_exists::<Workspace3d>),
    )
    .add_systems(OnExit(AppState::Play), stop)
    .add_systems(
        Update,
        (
            (controls, click_to_move, simulate, collect, rivals, doors)
                .chain()
                .run_if(playing),
            (story, game_rules, animate_idle),
        )
            .chain()
            .run_if(crate::options::running)
            .run_if(in_state(AppState::Play))
            .run_if(resource_exists::<Session3d>),
    )
    .add_systems(
        EguiPrimaryContextPass,
        play_ui
            .run_if(in_state(AppState::Play))
            .run_if(resource_exists::<Session3d>),
    );
}

fn build_grid(scene: &Scene3d, climb: f32) -> Grid {
    let mut grid = Grid::new((climb / TILE_STEP).floor().max(0.0) as i32);
    for tile in &scene.tiles {
        grid.set((tile.x, tile.z), tile.height);
        if tile.material == TileMaterial::Water {
            grid.block((tile.x, tile.z));
        }
    }
    for entity in scene.entities.iter().filter(|e| e.kind.is_solid()) {
        let (min, max) = (entity.min(), entity.max());
        for x in min.x.floor() as i32..max.x.ceil() as i32 {
            for z in min.z.floor() as i32..max.z.ceil() as i32 {
                let ground = scene.tile(x, z).map_or(0.0, |t| t.top());
                if max.y > ground + climb && min.y < ground + 1.8 {
                    grid.block((x, z));
                }
            }
        }
    }
    grid
}

type StartInputs<'w> = (
    Option<Res<'w, PlayChoice>>,
    Option<Res<'w, crate::options::GameRun>>,
    Res<'w, crate::options::PlayerStore>,
    Option<Res<'w, Travel>>,
    Option<Res<'w, Journey>>,
);

fn start(
    mut commands: Commands,
    workspace: Res<Workspace3d>,
    mut palette: ResMut<Palette3d>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut view: ResMut<IsoView>,
    (choice, game, store, travel, journey): StartInputs,
) {
    let (scene_name, loaded) = chosen_scene::<Scene3d>(&workspace, choice.as_deref());
    commands.remove_resource::<PlayChoice>();
    commands.remove_resource::<Travel>();
    let travel = travel.as_deref();
    let mut scene = loaded.unwrap_or_else(|| workspace.scene.clone());
    if let Some(player) = travel.and_then(|t| t.player.clone()) {
        game3d::bring_player(&mut scene, player);
    }
    let scene = &scene;
    if travel.is_none() {
        commands.insert_resource(Journey::default());
    }
    let memory = travel
        .filter(|t| t.carry.keeps_scenes())
        .and(journey.as_deref())
        .and_then(|j| j.scene(&scene_name))
        .cloned()
        .unwrap_or_default();
    let arrival = travel
        .and_then(|t| scene.arrival(&t.arrival))
        .map(|a| Vec3::new(a.position.x, a.min().y, a.position.z));
    let mut solids: Vec<Aabb> = scene
        .tiles
        .iter()
        .map(|t| Aabb::from_min_max(t.min(), t.max()))
        .collect();
    solids.extend(
        scene
            .entities
            .iter()
            .filter(|e| e.kind.is_solid())
            .map(|e| Aabb::new(e.position, e.size)),
    );
    let lowest = solids
        .iter()
        .map(|a| a.min().y)
        .fold(f32::INFINITY, f32::min);
    let kill_y = if lowest.is_finite() { lowest } else { 0.0 } - FALL_MARGIN;
    let editor_view = *view;
    let mut has_player = false;
    let mut player_spawned = None;

    spawn_scene(
        &mut commands,
        scene,
        &mut palette,
        &mut meshes,
        &mut materials,
        |commands, spawned, entity| {
            commands.entity(spawned).insert(PlayEntity);
            let Some(entity) = entity else { return };
            if let Some(pickup) = entity.role.as_ref().and_then(|r| r.pickup()) {
                commands.entity(spawned).insert((
                    Pickup3d {
                        item: pickup.item.trim().to_string(),
                        amount: pickup.amount,
                        base: entity.position,
                        size: entity.size,
                    },
                    PickupExtra {
                        id: entity.id,
                        heal: pickup.heal,
                        message: pickup.message.clone(),
                    },
                ));
                if memory.taken.contains(&entity.id) {
                    commands.entity(spawned).despawn();
                    return;
                }
            }
            if let Some(door) = entity.role.as_ref().and_then(|r| r.door()) {
                commands.entity(spawned).insert(Door3d {
                    name: entity.name.trim().to_string(),
                    door: door.clone(),
                    area: Aabb::new(entity.position, entity.size),
                    inside: None,
                });
            }
            if let Some(trigger) = entity.role.as_ref().and_then(|r| r.trigger()) {
                commands.entity(spawned).insert(Trigger3d {
                    id: entity.id,
                    message: trigger.message.clone(),
                    once: trigger.once,
                    area: Aabb::new(entity.position, entity.size),
                    inside: false,
                    fired: memory.fired.contains(&entity.id),
                });
            }
            if let Some(rival) = entity.role.as_ref().and_then(|r| r.rival())
                && entity.character.is_some()
            {
                commands.entity(spawned).insert(Rival3d::new(
                    rival.clone(),
                    entity.position,
                    entity.size,
                    entity.id,
                    entity.motions.clone(),
                ));
            }
            match entity.kind {
                EntityKind::Player(settings) => {
                    has_player = true;
                    player_spawned = Some((
                        spawned,
                        entity.position,
                        entity.size,
                        settings,
                        entity.motions.clone(),
                    ));
                    if entity.character.is_some() {
                        let idle = entity.motions.get(Slot::Idle);
                        commands.entity(spawned).insert(Animator::new(idle, 0.0));
                    }
                }
                _ if entity.character.is_some() => {
                    let idle = entity.motions.get(Slot::Idle);
                    commands
                        .entity(spawned)
                        .insert(Animator::new(idle, entity.id as f32 * 0.37));
                }
                _ => {}
            }
        },
    );

    let params_climb = Params::new(scene.gravity, 1.0, 1.0).step_height;
    if let Some((spawned, position, size, settings, motions)) = player_spawned {
        let position = arrival.map_or(position, |feet| feet + Vec3::Y * (size.y * 0.5 + 0.01));
        let params = Params::new(scene.gravity, settings.speed, settings.jump_speed);
        commands.entity(spawned).insert(Player3d {
            body: Body::new(position, size),
            params,
            spawn: position,
            size,
            yaw: 0.0,
            route: Vec::new(),
            motions,
            air_time: 0.0,
            landing: false,
        });
        view.focus = Vec3::new(position.x, 0.0, position.z);
        view.height = view.height.min(14.0);
    }

    let (inventory, progress) = match travel.filter(|t| t.carry.keeps_player()) {
        Some(t) => (
            t.inventory.clone().with(&scene.items()),
            t.progress.carried(&scene.rules),
        ),
        None => (Inventory::new(&scene.items()), Progress::new(&scene.rules)),
    };
    commands.insert_resource(Session3d {
        scene_name,
        solids,
        grid: build_grid(scene, params_climb),
        kill_y,
        editor_view,
        has_player,
        marker: None,
        inventory,
        rules: scene.rules.clone(),
        progress,
        targets: scene
            .entities
            .iter()
            .map(|e| {
                (
                    e.id,
                    Target {
                        name: e.name.clone(),
                        area: Aabb::new(e.position, e.size),
                    },
                )
            })
            .collect(),
        end_shown: false,
        story: Story::default(),
        door_hint: None,
        player: scene.player().cloned(),
        language: game.as_ref().and_then(|g| g.language(&store.current)),
    });
}

fn stop(
    mut commands: Commands,
    session: Option<Res<Session3d>>,
    mut view: ResMut<IsoView>,
    entities: Query<Entity, With<PlayEntity>>,
) {
    for entity in &entities {
        commands.entity(entity).despawn();
    }
    if let Some(session) = session {
        let (turn, yaw) = (view.turn, view.yaw);
        *view = IsoView {
            turn,
            yaw,
            ..session.editor_view
        };
    }
    commands.remove_resource::<Session3d>();
}

#[allow(clippy::too_many_arguments)]
fn controls(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    scroll: Res<bevy::input::mouse::AccumulatedMouseScroll>,
    motion: Res<bevy::input::mouse::AccumulatedMouseMotion>,
    area: Res<UiArea>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut view: ResMut<IsoView>,
    mut drag: ResMut<iso::IsoDrag>,
    session: Res<Session3d>,
    mut commands: Commands,
    mut next: ResMut<NextState<AppState>>,
) {
    iso::camera_controls(
        &keys, &mouse, &scroll, &motion, &area, &window, &mut view, &mut drag, false, true,
    );
    if keys.just_pressed(KeyCode::KeyR) {
        crate::intro::restart(&mut commands, &mut next, &session.scene_name);
    }
}

fn click_to_move(
    mouse: Res<ButtonInput<MouseButton>>,
    area: Res<UiArea>,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &GlobalTransform), With<IsoCamera>>,
    workspace: Res<Workspace3d>,
    mut session: ResMut<Session3d>,
    mut players: Query<&mut Player3d>,
) {
    if !workspace.scene.movement.click() || !mouse.just_pressed(MouseButton::Left) {
        return;
    }
    let (camera, transform) = *camera;
    let Some((cursor, ray)) = iso::cursor_ray(&window, camera, transform) else {
        return;
    };
    if !area.pointer_in_viewport(cursor) {
        return;
    }
    let Some(point) = pick_point(&workspace.scene, ray) else {
        return;
    };
    let goal = (point.x.floor() as i32, point.z.floor() as i32);
    for mut player in &mut players {
        let center = player.body.aabb.center;
        let start = (center.x.floor() as i32, center.z.floor() as i32);
        match find_path(&session.grid, start, goal) {
            Some(cells) => {
                player.route = cells
                    .into_iter()
                    .skip(1)
                    .map(|(x, z)| Vec2::new(x as f32 + 0.5, z as f32 + 0.5))
                    .collect();
                if player.route.is_empty() {
                    player.route.push(Vec2::new(point.x, point.z));
                }
                let ground = workspace
                    .scene
                    .tile(goal.0, goal.1)
                    .map_or(0.0, |t| t.top());
                session.marker = Some(Vec3::new(goal.0 as f32 + 0.5, ground, goal.1 as f32 + 0.5));
            }
            None => session.marker = None,
        }
    }
}

fn keyboard_direction(keys: &ButtonInput<KeyCode>, view: &IsoView) -> Vec2 {
    let pressed = |a: KeyCode, b: KeyCode| keys.any_pressed([a, b]) as i32 as f32;
    let forward =
        pressed(KeyCode::KeyW, KeyCode::ArrowUp) - pressed(KeyCode::KeyS, KeyCode::ArrowDown);
    let right =
        pressed(KeyCode::KeyD, KeyCode::ArrowRight) - pressed(KeyCode::KeyA, KeyCode::ArrowLeft);
    (view.forward() * forward + view.right() * right).normalize_or_zero()
}

type PlayerParts = (
    &'static mut Player3d,
    Option<(&'static Rig, &'static mut Animator)>,
    Entity,
);

#[allow(clippy::too_many_arguments)]
fn simulate(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    workspace: Res<Workspace3d>,
    mut session: ResMut<Session3d>,
    mut view: ResMut<IsoView>,
    mut gizmos: Gizmos,
    mut players: Query<PlayerParts>,
    mut transforms: Query<&mut Transform>,
) {
    let dt = time.delta_secs().min(MAX_DT);
    let movement = workspace.scene.movement;
    let jump_keys = [KeyCode::Space];
    let typed = if movement.keyboard() {
        keyboard_direction(&keys, &view)
    } else {
        Vec2::ZERO
    };
    for (mut player, rig, entity) in &mut players {
        let player = &mut *player;
        if typed != Vec2::ZERO {
            player.route.clear();
            session.marker = None;
        }
        let center = player.body.aabb.center;
        let here = Vec2::new(center.x, center.z);
        while player
            .route
            .first()
            .is_some_and(|next| next.distance(here) < ARRIVE)
        {
            player.route.remove(0);
        }
        if player.route.is_empty() {
            session.marker = None;
        }
        let direction = match player.route.first() {
            Some(next) if typed == Vec2::ZERO => (*next - here).normalize_or_zero(),
            _ => typed,
        };
        let input = Input {
            direction,
            jump_pressed: keys.any_just_pressed(jump_keys),
            jump_held: keys.any_pressed(jump_keys),
        };
        let running = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
        let mut params = player.params;
        if running {
            params.speed *= RUN_FACTOR;
        }
        let was_grounded = player.body.grounded;
        player.body.step(&session.solids, input, &params, dt);
        if player.body.aabb.center.y < session.kill_y {
            player.body = Body::new(player.spawn, player.size);
            player.route.clear();
        }
        let body = &player.body;
        let flat = Vec2::new(body.velocity.x, body.velocity.z);
        if flat.length() > 0.3 {
            let target = flat.x.atan2(flat.y);
            let mut delta = (target - player.yaw).rem_euclid(std::f32::consts::TAU);
            if delta > std::f32::consts::PI {
                delta -= std::f32::consts::TAU;
            }
            player.yaw += delta * (1.0 - (-16.0 * dt).exp());
        }
        let speed = flat.length();
        if body.grounded {
            if !was_grounded && player.air_time > LAND_AIR_TIME {
                player.landing = true;
            }
            player.air_time = 0.0;
        } else {
            player.air_time += dt;
            player.landing = false;
        }
        let position = body.aabb.center;
        if let Ok(mut transform) = transforms.get_mut(entity) {
            *transform = match rig {
                Some(_) => model::feet_transform(position, player.size, player.yaw),
                None => Transform::from_translation(position).with_scale(player.size),
            };
        }
        if let Some((rig, mut animator)) = rig {
            let walk_speed = player.params.speed.max(0.1);
            let land = player.motions.get(Slot::Land);
            if player.landing
                && (speed > walk_speed * 0.5
                    || (*animator.current() == land && animator.finished(&workspace.motions)))
            {
                player.landing = false;
            }
            let slot = if !body.grounded {
                if body.velocity.y > 0.0 {
                    Slot::Jump
                } else {
                    Slot::Fall
                }
            } else if player.landing {
                Slot::Land
            } else if speed > walk_speed * 1.15 {
                Slot::Run
            } else if speed > 0.3 {
                Slot::Walk
            } else {
                Slot::Idle
            };
            animator.play(player.motions.get(slot));
            let rate = match slot {
                Slot::Walk => (speed / walk_speed).clamp(0.5, 1.5),
                Slot::Run => (speed / (walk_speed * RUN_FACTOR)).clamp(0.6, 1.5),
                _ => 1.0,
            };
            let pose = animator.update(dt, rate, &workspace.motions);
            model::apply_pose(rig, &pose, &mut transforms);
        }
        let follow = 1.0 - (-6.0 * dt).exp();
        view.focus = view
            .focus
            .lerp(Vec3::new(position.x, 0.0, position.z), follow);
    }
    if let Some(marker) = session.marker {
        gizmos.circle(
            Isometry3d::new(
                marker + Vec3::Y * 0.02,
                Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2),
            ),
            0.3,
            Color::srgb(1.0, 0.85, 0.3),
        );
    }
}

fn collect(
    mut commands: Commands,
    time: Res<Time>,
    mut session: ResMut<Session3d>,
    mut journey: ResMut<Journey>,
    players: Query<&Player3d>,
    mut pickups: Query<(Entity, &Pickup3d, &PickupExtra, &mut Transform)>,
) {
    let mut spinning = pickups.transmute_lens::<(&Pickup3d, &mut Transform)>();
    game3d::spin_pickups(&time, &mut spinning.query());
    for player in &players {
        for (entity, pickup, extra, _) in &pickups {
            if game3d::touches(&player.body.aabb, pickup) {
                session.inventory.add(&pickup.item, pickup.amount);
                session.progress.heal(extra.heal);
                if !extra.message.is_empty() {
                    session.story.push(extra.message.clone());
                }
                journey
                    .scene_mut(&session.scene_name)
                    .taken
                    .insert(extra.id);
                commands.entity(entity).despawn();
            }
        }
    }
}

type RivalParts = (
    &'static mut Rival3d,
    Option<(&'static Rig, &'static mut Animator)>,
    Entity,
);

fn rivals(
    time: Res<Time>,
    workspace: Res<Workspace3d>,
    mut session: ResMut<Session3d>,
    mut players: Query<&mut Player3d>,
    mut rivals: Query<RivalParts>,
    mut transforms: Query<&mut Transform>,
) {
    let dt = time.delta_secs().min(MAX_DT);
    let player_at = players.iter().next().map(|p| p.body.aabb.center);
    for (mut rival, rig, entity) in &mut rivals {
        rival.think(&session.grid, player_at, dt);
        let gait = rival.advance(&session.grid, dt);
        if let Ok(mut transform) = transforms.get_mut(entity) {
            *transform = model::feet_transform(rival.center, rival.size, rival.yaw);
        }
        if let Some((rig, mut animator)) = rig {
            let slot = match gait {
                Gait::Idle => Slot::Idle,
                Gait::Walk => Slot::Walk,
                Gait::Run => Slot::Run,
            };
            animator.play(rival.motions.get(slot));
            let pose = animator.update(dt, 1.0, &workspace.motions);
            model::apply_pose(rig, &pose, &mut transforms);
        }
        for mut player in &mut players {
            if !rival.touches(&player.body.aabb) {
                continue;
            }
            if !session.progress.has_health() {
                player.body = Body::new(player.spawn, player.size);
                player.route.clear();
                session.marker = None;
                rival.back_off();
            } else if session.progress.hit(rival.data.damage) {
                let away = (player.body.aabb.center - rival.center) * Vec3::new(1.0, 0.0, 1.0);
                let push = away.normalize_or(Vec3::X) * KNOCKBACK;
                player.body.velocity = push + Vec3::Y * KNOCKBACK;
                player.body.grounded = false;
                player.route.clear();
                session.marker = None;
                rival.back_off();
            }
        }
    }
}

fn doors(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    workspace: Res<Workspace3d>,
    mut session: ResMut<Session3d>,
    mut next: ResMut<NextState<AppState>>,
    players: Query<&Player3d>,
    mut doors: Query<&mut Door3d>,
) {
    let pressed = keys.just_pressed(KeyCode::KeyE);
    session.door_hint = None;
    let mut going = None;
    for player in &players {
        for mut door in &mut doors {
            if door.update(&player.body.aabb, pressed) && going.is_none() {
                going = Some(door.door.clone());
            }
            if door.shows_hint() {
                session.door_hint = Some(door.name.clone());
            }
        }
    }
    let Some(door) = going else { return };
    if !workspace.scenes.contains(&door.scene) {
        warn!("door leads to a missing scene: {}", door.scene);
        return;
    }
    commands.insert_resource(Travel {
        arrival: door.arrival,
        carry: door.carry,
        player: session.player.clone(),
        inventory: session.inventory.clone(),
        progress: session.progress.clone(),
    });
    crate::intro::restart(&mut commands, &mut next, &door.scene);
}

fn playing(session: Option<Res<Session3d>>) -> bool {
    session.is_some_and(|s| s.progress.outcome.is_none() && !s.story.paused())
}

fn story(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut session: ResMut<Session3d>,
    mut journey: ResMut<Journey>,
    players: Query<&Player3d>,
    mut triggers: Query<&mut Trigger3d>,
) {
    let session = &mut *session;
    if session.progress.outcome.is_some() {
        return;
    }
    for player in &players {
        for mut trigger in &mut triggers {
            if let Some(message) = trigger.enter(&player.body.aabb) {
                session.story.push(message);
                journey
                    .scene_mut(&session.scene_name)
                    .fired
                    .insert(trigger.id);
            }
        }
    }
    let length = session
        .story
        .current
        .as_ref()
        .map_or(0, |m| m.shown(session.language.as_deref()).chars().count());
    let dismiss = [KeyCode::Space, KeyCode::Enter, KeyCode::KeyE];
    if session.story.paused() && keys.any_just_pressed(dismiss) {
        session.story.press(length);
    }
    session.story.tick(time.delta_secs().min(MAX_DT), length);
}

#[allow(clippy::too_many_arguments)]
fn game_rules(
    mut commands: Commands,
    time: Res<Time>,
    workspace: Res<Workspace3d>,
    mut session: ResMut<Session3d>,
    mut next: ResMut<NextState<AppState>>,
    players: Query<(&Player3d, Entity)>,
    mut visibility: Query<&mut Visibility>,
) {
    let dt = time.delta_secs().min(MAX_DT);
    let session = &mut *session;
    if session.story.paused() {
        return;
    }
    let mut reached = Vec::new();
    for (player, entity) in &players {
        for (id, target) in &session.targets {
            if target.reached_by(&player.body.aabb) {
                reached.push(*id);
            }
        }
        let blink = session.progress.hurt > 0.0 && (session.progress.hurt * 12.0) as i32 % 2 == 0;
        if let Ok(mut shown) = visibility.get_mut(entity) {
            *shown = if blink {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            };
        }
    }
    session.progress.reached.extend(reached);
    session
        .progress
        .tick(&session.rules, &session.inventory, dt);
    let Some(outcome) = session.progress.outcome else {
        return;
    };
    if session.end_shown || session.progress.ended < game3d::END_DELAY {
        return;
    }
    let screen = match outcome {
        Outcome::Win => workspace.startup.win.clone(),
        Outcome::Lose => workspace.startup.lose.clone(),
    };
    if let Some(screen) = screen {
        session.end_shown = true;
        crate::intro::menu_only(&mut commands, screen);
        next.set(AppState::Intro);
    }
}

type Bystander = (Without<Player3d>, Without<Rival3d>);

fn animate_idle(
    time: Res<Time>,
    workspace: Res<Workspace3d>,
    mut idle: Query<(&mut Animator, &Rig), Bystander>,
    mut transforms: Query<&mut Transform>,
) {
    for (mut animator, rig) in &mut idle {
        let pose = animator.update(time.delta_secs(), 1.0, &workspace.motions);
        model::apply_pose(rig, &pose, &mut transforms);
    }
}

fn play_ui(
    mut contexts: EguiContexts,
    mut area: ResMut<UiArea>,
    mut session: ResMut<Session3d>,
    workspace: Res<Workspace3d>,
    game: Option<Res<crate::options::GameRun>>,
    mut next: ResMut<NextState<AppState>>,
    mut commands: Commands,
) -> Result {
    let ctx = contexts.ctx_mut()?;
    let mut root = view::root_ui(ctx);
    let movement = workspace.scene.movement;
    egui::Panel::top("play3d_bar").show(&mut root, |ui| {
        ui.horizontal(|ui| {
            if ui.button(t("stop")).on_hover_text("F6").clicked() {
                next.set(AppState::Editor);
            }
            ui.separator();
            ui.label(tf("playing_scene", &[("scene", &session.scene_name)]));
            ui.separator();
            if session.has_player {
                let mut help = Vec::new();
                if movement.keyboard() {
                    help.push(t("wasd_or_arrows_move"));
                }
                if movement.click() {
                    help.push(t("click_walk_there"));
                }
                help.push(t("shift_run"));
                help.extend([
                    t("space_jump"),
                    t("q_e_rotate"),
                    t("r_restart"),
                    t("esc_stop"),
                ]);
                ui.weak(help.join("   "));
            } else {
                ui.colored_label(
                    ui.visuals().warn_fg_color,
                    t("this_scene_has_no_player_add_one_in_the"),
                );
            }
        });
    });
    let viewport = root.available_rect_before_wrap();
    let default_style = strator_project::SettingsStyle::default();
    let style = game.as_ref().map_or(&default_style, |g| &g.settings.style);
    game3d::paint_hud(
        ctx,
        viewport,
        &game3d::Hud {
            inventory: &session.inventory,
            style,
            rules: &session.rules,
            progress: &session.progress,
            targets: &session.targets,
        },
    );
    if session.story.current.is_none()
        && let Some(name) = &session.door_hint
    {
        game3d::door_hint(ctx, viewport, &tf("door_hint", &[("name", name)]), style);
    }
    if session.progress.outcome.is_none()
        && let Some(message) = &session.story.current
    {
        let text = message.shown(session.language.as_deref());
        if game3d::message_box(ctx, viewport, &session.story, text, style) {
            let length = text.chars().count();
            session.story.press(length);
        }
    }
    let has_screen = |outcome: Outcome| match outcome {
        Outcome::Win => workspace.startup.win.is_some(),
        Outcome::Lose => workspace.startup.lose.is_some(),
    };
    if let Some(outcome) = session.progress.outcome
        && session.progress.ended >= game3d::END_DELAY
        && !has_screen(outcome)
    {
        match game3d::end_panel(ctx, viewport, outcome, style) {
            Some(true) => crate::intro::restart(&mut commands, &mut next, &session.scene_name),
            Some(false) => next.set(AppState::Editor),
            None => {}
        }
    }
    view::finish_ui(&mut area, ctx, Some(viewport));
    area.modal_open = false;
    Ok(())
}
