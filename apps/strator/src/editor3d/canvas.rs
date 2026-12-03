use bevy::camera::visibility::RenderLayers;
use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use strator_physics3d::Aabb;
use strator_project::{Entity3d, Rival, RivalMove, Role, Scene3d, Tile};

use super::{Brush, Tool3d, Workspace3d};
use crate::AppState;
use crate::iso::{self, IsoCamera, IsoDrag, IsoView};
use crate::model::{self, Palette3d};
use crate::view::UiArea;

const SELECT: Color = Color::srgb(1.0, 0.82, 0.25);
const HOVER: Color = Color::srgba(1.0, 1.0, 1.0, 0.7);
const PATH: Color = Color::srgb(0.35, 0.85, 1.0);
const SIGHT: Color = Color::srgba(1.0, 0.35, 0.3, 0.8);
const TRIGGER: Color = Color::srgb(0.75, 0.5, 1.0);
const DOOR: Color = Color::srgb(1.0, 0.6, 0.2);
const ARRIVAL: Color = Color::srgb(0.35, 0.9, 0.55);

#[derive(Component)]
pub struct Canvas3dEntity;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Target {
    Tile {
        x: i32,
        z: i32,
        point: Vec3,
        normal: Vec3,
    },
    Entity {
        id: u64,
        point: Vec3,
        normal: Vec3,
    },
    Ground {
        point: Vec3,
    },
}

impl Target {
    pub fn point(&self) -> Vec3 {
        match *self {
            Target::Tile { point, .. }
            | Target::Entity { point, .. }
            | Target::Ground { point } => point,
        }
    }

    fn cell(&self) -> (i32, i32) {
        match *self {
            Target::Tile { x, z, .. } => (x, z),
            Target::Entity { point, .. } | Target::Ground { point } => {
                (point.x.floor() as i32, point.z.floor() as i32)
            }
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum Drag {
    Move { id: u64, offset: Vec2, plane: f32 },
    Paint,
    Erase,
}

#[derive(Resource, Default)]
pub struct Canvas3d {
    rendered: Option<Scene3d>,
    drag: Option<Drag>,
    pub hover: Option<Target>,
    framed: Option<String>,
    pub pick_path: Option<u64>,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Canvas3d>()
        .add_systems(OnExit(AppState::Editor), clear)
        .add_systems(
            Update,
            (frame_scene, shortcuts, pointer, sync_entities, overlay)
                .chain()
                .run_if(in_state(AppState::Editor))
                .run_if(resource_exists::<Workspace3d>),
        );
}

fn clear(
    mut commands: Commands,
    mut canvas: ResMut<Canvas3d>,
    entities: Query<Entity, With<Canvas3dEntity>>,
) {
    for entity in &entities {
        commands.entity(entity).despawn();
    }
    let framed = canvas.framed.take();
    *canvas = Canvas3d {
        framed,
        ..default()
    };
}

pub fn fit(scene: &Scene3d) -> IsoView {
    let mut lo = Vec3::splat(f32::INFINITY);
    let mut hi = Vec3::splat(f32::NEG_INFINITY);
    for tile in &scene.tiles {
        lo = lo.min(tile.min());
        hi = hi.max(tile.max());
    }
    for entity in &scene.entities {
        lo = lo.min(entity.min());
        hi = hi.max(entity.max());
    }
    if !lo.is_finite() || !hi.is_finite() {
        return IsoView::default();
    }
    let span = (hi.x - lo.x).max(hi.z - lo.z);
    IsoView {
        focus: Vec3::new((lo.x + hi.x) * 0.5, 0.0, (lo.z + hi.z) * 0.5),
        height: (span * 0.9).clamp(6.0, 60.0),
        ..default()
    }
}

fn frame_scene(
    mut canvas: ResMut<Canvas3d>,
    workspace: Res<Workspace3d>,
    mut view: ResMut<IsoView>,
) {
    if canvas.framed == workspace.current {
        return;
    }
    let turn = view.turn;
    let yaw = view.yaw;
    *view = IsoView {
        turn,
        yaw,
        ..fit(&workspace.scene)
    };
    canvas.framed = workspace.current.clone();
}

fn tile_aabb(tile: &Tile) -> Aabb {
    Aabb::from_min_max(tile.min(), tile.max())
}

fn face_normal(aabb: &Aabb, point: Vec3) -> Vec3 {
    let local = (point - aabb.center) / aabb.half.max(Vec3::splat(1e-4));
    let abs = local.abs();
    if abs.y >= abs.x && abs.y >= abs.z {
        Vec3::Y * local.y.signum()
    } else if abs.x >= abs.z {
        Vec3::X * local.x.signum()
    } else {
        Vec3::Z * local.z.signum()
    }
}

pub fn pick(scene: &Scene3d, ray: Ray3d, entities: bool, tiles: bool) -> Option<Target> {
    let origin = ray.origin;
    let direction = *ray.direction;
    let mut best: Option<(f32, Target)> = None;
    let mut consider = |t: f32, target: Target| {
        if best.is_none_or(|(b, _)| t < b) {
            best = Some((t, target));
        }
    };
    if entities {
        for entity in &scene.entities {
            let aabb = Aabb::new(entity.position, entity.size);
            if let Some(t) = aabb.ray_hit(origin, direction) {
                let point = origin + direction * t;
                let normal = face_normal(&aabb, point);
                consider(
                    t,
                    Target::Entity {
                        id: entity.id,
                        point,
                        normal,
                    },
                );
            }
        }
    }
    if tiles {
        for tile in &scene.tiles {
            let aabb = tile_aabb(tile);
            if let Some(t) = aabb.ray_hit(origin, direction) {
                let point = origin + direction * t;
                let normal = face_normal(&aabb, point);
                consider(
                    t,
                    Target::Tile {
                        x: tile.x,
                        z: tile.z,
                        point,
                        normal,
                    },
                );
            }
        }
    }
    best.map(|(_, target)| target)
        .or_else(|| iso::ray_plane(ray, 0.0).map(|point| Target::Ground { point }))
}

pub fn pick_point(scene: &Scene3d, ray: Ray3d) -> Option<Vec3> {
    pick(scene, ray, true, true).map(|t| t.point())
}

fn shortcuts(
    keys: Res<ButtonInput<KeyCode>>,
    area: Res<UiArea>,
    mut workspace: ResMut<Workspace3d>,
    mut canvas: ResMut<Canvas3d>,
    mut view: ResMut<IsoView>,
    mut commands: Commands,
    mut next: ResMut<NextState<AppState>>,
) {
    if area.keyboard_busy || workspace.dialog.is_some() {
        return;
    }
    let ctrl = keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]);
    let shift = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    let pressed = |key| keys.just_pressed(key);
    if ctrl {
        if pressed(KeyCode::KeyS) {
            workspace.save();
        }
        if pressed(KeyCode::KeyZ) {
            if shift {
                workspace.redo()
            } else {
                workspace.undo()
            }
        }
        if pressed(KeyCode::KeyY) {
            workspace.redo();
        }
        if pressed(KeyCode::KeyD) && workspace.startup_edit.is_none() {
            workspace.duplicate_selected();
        }
        return;
    }
    if workspace.startup_edit.is_some() {
        if pressed(KeyCode::F5) && workspace.current.is_some() {
            crate::intro::begin(&workspace, &mut commands, &mut next);
        }
        return;
    }
    let tools = [
        (KeyCode::Digit1, Tool3d::Select),
        (KeyCode::KeyV, Tool3d::Select),
        (KeyCode::Digit2, Tool3d::Paint),
        (KeyCode::KeyB, Tool3d::Paint),
        (KeyCode::Digit3, Tool3d::Raise),
        (KeyCode::Digit4, Tool3d::Lower),
        (KeyCode::Digit5, Tool3d::Erase),
        (KeyCode::KeyX, Tool3d::Erase),
        (KeyCode::Digit6, Tool3d::Box),
    ];
    for (key, tool) in tools {
        if pressed(key) {
            workspace.tool = tool;
        }
    }
    if pressed(KeyCode::Delete) || pressed(KeyCode::Backspace) {
        workspace.delete_selected();
    }
    if pressed(KeyCode::Escape) && canvas.pick_path.take().is_some() {
        return;
    }
    if pressed(KeyCode::Escape) {
        canvas.drag = None;
        workspace.selected = None;
    }
    if pressed(KeyCode::Home) || pressed(KeyCode::KeyF) {
        let (turn, yaw) = (view.turn, view.yaw);
        *view = IsoView {
            turn,
            yaw,
            ..fit(&workspace.scene)
        };
    }
    if pressed(KeyCode::F5) && workspace.current.is_some() {
        crate::intro::begin(&workspace, &mut commands, &mut next);
    }

    let step = if shift || !workspace.snap { 0.1 } else { 0.5 };
    let forward = view.forward();
    let right = view.right();
    let mut nudge = Vec3::ZERO;
    for (key, dir) in [
        (KeyCode::ArrowUp, Vec3::new(forward.x, 0.0, forward.y)),
        (KeyCode::ArrowDown, -Vec3::new(forward.x, 0.0, forward.y)),
        (KeyCode::ArrowRight, Vec3::new(right.x, 0.0, right.y)),
        (KeyCode::ArrowLeft, -Vec3::new(right.x, 0.0, right.y)),
        (KeyCode::PageUp, Vec3::Y),
        (KeyCode::PageDown, Vec3::NEG_Y),
    ] {
        if pressed(key) {
            let axis = if dir.y != 0.0 {
                dir
            } else if dir.x.abs() > dir.z.abs() {
                Vec3::X * dir.x.signum()
            } else {
                Vec3::Z * dir.z.signum()
            };
            nudge += axis * step;
        }
    }
    if nudge != Vec3::ZERO
        && let Some(id) = workspace.selected
        && let Some(entity) = workspace.scene.get_mut(id)
    {
        entity.position += nudge;
    }
}

#[allow(clippy::too_many_arguments)]
fn pointer(
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &GlobalTransform), With<IsoCamera>>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    scroll: Res<AccumulatedMouseScroll>,
    motion: Res<AccumulatedMouseMotion>,
    area: Res<UiArea>,
    brush: Res<Brush>,
    mut view: ResMut<IsoView>,
    mut drag: ResMut<IsoDrag>,
    mut workspace: ResMut<Workspace3d>,
    mut canvas: ResMut<Canvas3d>,
) {
    let modal = workspace.dialog.is_some();
    iso::camera_controls(
        &keys,
        &mouse,
        &scroll,
        &motion,
        &area,
        &window,
        &mut view,
        &mut drag,
        !modal,
        !area.keyboard_busy && !modal,
    );
    let (camera, transform) = *camera;
    let Some((cursor, ray)) = iso::cursor_ray(&window, camera, transform) else {
        canvas.hover = None;
        return;
    };
    let inside = area.pointer_in_viewport(cursor) && !modal;
    let tool = workspace.tool;
    let hover = inside
        .then(|| match tool {
            Tool3d::Select => pick(&workspace.scene, ray, true, true),
            Tool3d::Box => pick(&workspace.scene, ray, true, true),
            _ => pick(&workspace.scene, ray, false, true),
        })
        .flatten();
    canvas.hover = hover;

    if let Some(id) = canvas.pick_path
        && workspace.selected != Some(id)
    {
        canvas.pick_path = None;
    }
    if mouse.just_pressed(MouseButton::Left)
        && inside
        && let Some(id) = canvas.pick_path
    {
        if let Some(target) = hover {
            add_patrol_point(&mut workspace, id, target.cell());
        }
        return;
    }
    if mouse.just_pressed(MouseButton::Left) && inside && workspace.current.is_some() {
        canvas.drag = begin(&mut workspace, hover, ray, *brush);
    }
    if mouse.pressed(MouseButton::Left)
        && let Some(drag) = canvas.drag
    {
        update(&mut workspace, drag, hover, ray, *brush);
    }
    if mouse.just_released(MouseButton::Left) {
        canvas.drag = None;
    }
}

fn begin(
    workspace: &mut Workspace3d,
    hover: Option<Target>,
    ray: Ray3d,
    brush: Brush,
) -> Option<Drag> {
    match workspace.tool {
        Tool3d::Select => {
            let Some(Target::Entity { id, .. }) = hover else {
                workspace.selected = None;
                return None;
            };
            workspace.selected = Some(id);
            let entity = workspace.scene.get(id)?;
            let plane = entity.min().y;
            let point = iso::ray_plane(ray, plane)?;
            let offset = Vec2::new(entity.position.x - point.x, entity.position.z - point.z);
            Some(Drag::Move { id, offset, plane })
        }
        Tool3d::Paint => {
            paint(workspace, hover, brush);
            Some(Drag::Paint)
        }
        Tool3d::Erase => {
            erase(workspace, hover);
            Some(Drag::Erase)
        }
        Tool3d::Raise | Tool3d::Lower => {
            let delta = if workspace.tool == Tool3d::Raise {
                1
            } else {
                -1
            };
            if let Some(Target::Tile { x, z, .. }) = hover
                && let Some(tile) = workspace.scene.tile(x, z).copied()
            {
                workspace
                    .scene
                    .set_tile(x, z, tile.height + delta, tile.material);
            }
            None
        }
        Tool3d::Box => {
            place_box(workspace, hover);
            None
        }
    }
}

fn update(
    workspace: &mut Workspace3d,
    drag: Drag,
    hover: Option<Target>,
    ray: Ray3d,
    brush: Brush,
) {
    match drag {
        Drag::Move { id, offset, plane } => {
            let Some(point) = iso::ray_plane(ray, plane) else {
                return;
            };
            let snap = workspace.snap;
            let Some(entity) = workspace.scene.get_mut(id) else {
                return;
            };
            let mut center = Vec2::new(point.x, point.z) + offset;
            if snap {
                let half = Vec2::new(entity.size.x, entity.size.z) * 0.5;
                center = ((center - half) * 2.0).round() / 2.0 + half;
            }
            entity.position.x = center.x;
            entity.position.z = center.y;
        }
        Drag::Paint => paint(workspace, hover, brush),
        Drag::Erase => erase(workspace, hover),
    }
}

fn add_patrol_point(workspace: &mut Workspace3d, id: u64, (x, z): (i32, i32)) {
    if let Some(Role::Rival(rival)) = workspace.scene.get_mut(id).and_then(|e| e.role.as_mut())
        && rival.path.last() != Some(&[x, z])
    {
        rival.path.push([x, z]);
    }
}

fn paint(workspace: &mut Workspace3d, hover: Option<Target>, brush: Brush) {
    let Some(target) = hover else { return };
    let (x, z) = target.cell();
    let current = workspace.scene.tile(x, z).copied();
    if current.is_none_or(|t| t.height != brush.height || t.material != brush.material) {
        workspace.scene.set_tile(x, z, brush.height, brush.material);
    }
}

fn erase(workspace: &mut Workspace3d, hover: Option<Target>) {
    if let Some(Target::Tile { x, z, .. }) = hover {
        workspace.scene.remove_tile(x, z);
    }
}

fn place_box(workspace: &mut Workspace3d, hover: Option<Target>) {
    let Some(target) = hover else { return };
    let (normal, point) = match target {
        Target::Tile { normal, point, .. } | Target::Entity { normal, point, .. } => {
            (normal, point)
        }
        Target::Ground { point } => (Vec3::Y, point),
    };
    let probe = point + normal * 0.01;
    let cell = (probe.x.floor(), probe.z.floor());
    let base = if normal.y > 0.5 {
        point.y
    } else {
        workspace.ground_at(probe.x, probe.z)
    };
    let center = Vec3::new(cell.0 + 0.5, base + 0.5, cell.1 + 0.5);
    workspace.add_entity(Entity3d::block(center, Vec3::ONE));
}

#[allow(clippy::too_many_arguments)]
fn sync_entities(
    mut commands: Commands,
    mut canvas: ResMut<Canvas3d>,
    workspace: Res<Workspace3d>,
    mut palette: ResMut<Palette3d>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut clear: ResMut<ClearColor>,
    entities: Query<Entity, With<Canvas3dEntity>>,
) {
    let [r, g, b] = workspace.scene.background;
    clear.0 = Color::srgb(r, g, b);
    if canvas.rendered.as_ref() == Some(&workspace.scene) {
        return;
    }
    for entity in &entities {
        commands.entity(entity).despawn();
    }
    spawn_scene(
        &mut commands,
        &workspace.scene,
        &mut palette,
        &mut meshes,
        &mut materials,
        |commands, entity, _| {
            commands.entity(entity).insert(Canvas3dEntity);
        },
    );
    canvas.rendered = Some(workspace.scene.clone());
}

pub fn spawn_scene(
    commands: &mut Commands,
    scene: &Scene3d,
    palette: &mut Palette3d,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    mut tag: impl FnMut(&mut Commands, Entity, Option<&Entity3d>),
) {
    for tile in &scene.tiles {
        let (min, max) = (tile.min(), tile.max());
        let mut color = tile.material.color();
        if (tile.x + tile.z).rem_euclid(2) == 0 {
            color = color.map(|c| c * 0.93);
        }
        let entity = commands
            .spawn(model::box_bundle(
                palette,
                meshes,
                materials,
                (min + max) * 0.5,
                max - min,
                color,
            ))
            .id();
        tag(commands, entity, None);
    }
    for entity in &scene.entities {
        if entity.is_area() {
            let spawned = commands
                .spawn((
                    Transform::from_translation(entity.position),
                    Visibility::default(),
                ))
                .id();
            tag(commands, spawned, Some(entity));
            continue;
        }
        let spawned = match &entity.character {
            Some(look) => model::spawn_character(
                commands,
                palette,
                meshes,
                materials,
                look,
                model::feet_transform(entity.position, entity.size, 0.0),
                &RenderLayers::default(),
            ),
            None => commands
                .spawn(model::box_bundle(
                    palette,
                    meshes,
                    materials,
                    entity.position,
                    entity.size,
                    entity.color,
                ))
                .id(),
        };
        tag(commands, spawned, Some(entity));
    }
}

fn ground_point(scene: &Scene3d, x: i32, z: i32) -> Vec3 {
    let top = scene.tile(x, z).map_or(0.0, |t| t.top());
    Vec3::new(x as f32 + 0.5, top + 0.05, z as f32 + 0.5)
}

fn flat_circle(gizmos: &mut Gizmos, center: Vec3, radius: f32, color: Color) {
    gizmos.circle(
        Isometry3d::new(center, Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)),
        radius,
        color,
    );
}

fn rival_overlay(gizmos: &mut Gizmos, scene: &Scene3d, entity: &Entity3d, rival: &Rival) {
    let feet = Vec3::new(entity.position.x, entity.min().y + 0.05, entity.position.z);
    if rival.chase {
        flat_circle(gizmos, feet, rival.sight, SIGHT);
    }
    match rival.moves {
        RivalMove::Wander => {
            let r = rival.wander as f32;
            let center = Vec3::new(
                entity.position.x.floor() + 0.5,
                feet.y,
                entity.position.z.floor() + 0.5,
            );
            gizmos.cube(
                Transform::from_translation(center).with_scale(Vec3::new(
                    2.0 * r + 1.0,
                    0.02,
                    2.0 * r + 1.0,
                )),
                PATH,
            );
        }
        RivalMove::Patrol => {
            let mut points: Vec<Vec3> = rival
                .path
                .iter()
                .map(|[x, z]| ground_point(scene, *x, *z))
                .collect();
            if points.len() == 1 {
                points.insert(0, feet);
            }
            for point in &points {
                flat_circle(gizmos, *point, 0.2, PATH);
            }
            if points.len() > 1 {
                points.push(points[0]);
                gizmos.linestrip(points, PATH);
            }
        }
        RivalMove::Stand => {}
    }
}

fn overlay(mut gizmos: Gizmos, workspace: Res<Workspace3d>, canvas: Res<Canvas3d>) {
    let cube = |gizmos: &mut Gizmos, center: Vec3, size: Vec3, color: Color| {
        gizmos.cube(
            Transform::from_translation(center).with_scale(size + Vec3::splat(0.02)),
            color,
        );
    };
    for entity in &workspace.scene.entities {
        let color = match &entity.role {
            Some(Role::Trigger(_)) => TRIGGER,
            Some(Role::Door(_)) => DOOR,
            Some(Role::Arrival) => ARRIVAL,
            _ => continue,
        };
        let ground = Vec3::new(entity.position.x, entity.min().y + 0.03, entity.position.z);
        let flat = Isometry3d::new(ground, Quat::from_rotation_x(std::f32::consts::FRAC_PI_2));
        if entity.role == Some(Role::Arrival) {
            gizmos.rect(flat, Vec2::new(entity.size.x, entity.size.z) * 0.8, color);
            gizmos.circle(flat, entity.size.x.min(entity.size.z) * 0.25, color);
            gizmos.line(ground, ground + Vec3::Y * 1.2, color);
            continue;
        }
        if workspace.selected != Some(entity.id) {
            cube(&mut gizmos, entity.position, entity.size, color);
        }
        gizmos.rect(flat, Vec2::new(entity.size.x, entity.size.z) * 0.8, color);
    }
    if let Some(entity) = workspace.selected.and_then(|id| workspace.scene.get(id)) {
        cube(&mut gizmos, entity.position, entity.size, SELECT);
        if let Some(Role::Rival(rival)) = &entity.role {
            rival_overlay(&mut gizmos, &workspace.scene, entity, rival);
        }
    }
    let Some(target) = canvas.hover else { return };
    match workspace.tool {
        Tool3d::Select => {
            if let Target::Entity { id, .. } = target
                && workspace.selected != Some(id)
                && let Some(entity) = workspace.scene.get(id)
            {
                cube(&mut gizmos, entity.position, entity.size, HOVER);
            }
        }
        _ => {
            let (x, z) = target.cell();
            let top = workspace.scene.tile(x, z).map_or(0.0, |t| t.top());
            let center = Vec3::new(x as f32 + 0.5, top, z as f32 + 0.5);
            cube(&mut gizmos, center, Vec3::new(1.0, 0.02, 1.0), HOVER);
        }
    }
}
