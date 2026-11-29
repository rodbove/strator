use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseScrollUnit};
use bevy::math::Isometry2d;
use bevy::prelude::*;
use bevy::window::{FileDragAndDrop, PrimaryWindow};
use strator_project::{Entity2d, EntityKind, Scene2d};

use super::{Tool, Workspace};
use crate::AppState;
use crate::i18n::t;
use crate::images::{self, ImageCache, Visuals};
use crate::view::{self, MAX_ZOOM, MIN_ZOOM, UiArea, ViewCamera, WorldCamera};

const HANDLE_PX: f32 = 8.0;
const SELECT: Color = Color::srgb(1.0, 0.82, 0.25);
const HOVER: Color = Color::srgba(1.0, 1.0, 1.0, 0.35);

#[derive(Component)]
pub struct CanvasEntity;

#[derive(Debug, Clone, Copy)]
enum Drag {
    Move { id: u64, offset: Vec2 },
    Resize { id: u64, anchor: Vec2 },
    Draw { start: Vec2 },
}

#[derive(Resource, Default)]
pub struct Canvas {
    rendered: Option<Scene2d>,
    drag: Option<Drag>,
    panning: bool,
    pub cursor: Option<Vec2>,
    hovered: Option<u64>,
    framed: Option<String>,
    grid: Option<GridKey>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct GridKey {
    lo: IVec2,
    hi: IVec2,
    step: u32,
    zoom: u32,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Canvas>()
        .add_systems(OnExit(AppState::Editor), clear_canvas)
        .add_systems(
            Update,
            (
                frame_scene,
                file_drops,
                shortcuts,
                pointer,
                sync_entities,
                sync_grid,
                draw_overlay,
            )
                .chain()
                .run_if(in_state(AppState::Editor))
                .run_if(resource_exists::<Workspace>),
        );
}

fn clear_canvas(
    mut commands: Commands,
    mut canvas: ResMut<Canvas>,
    entities: Query<Entity, With<CanvasEntity>>,
) {
    for entity in &entities {
        commands.entity(entity).despawn();
    }
    let framed = canvas.framed.take();
    *canvas = Canvas {
        framed,
        ..default()
    };
}

fn frame_scene(
    mut canvas: ResMut<Canvas>,
    workspace: Res<Workspace>,
    area: Res<UiArea>,
    mut view: ResMut<ViewCamera>,
) {
    if canvas.framed == workspace.current {
        return;
    }
    let Some(rect) = area.viewport else { return };
    *view = fit(&workspace.scene, Vec2::new(rect.width(), rect.height()));
    canvas.framed = workspace.current.clone();
}

pub fn fit(scene: &Scene2d, viewport: Vec2) -> ViewCamera {
    let mut lo = Vec2::splat(f32::INFINITY);
    let mut hi = Vec2::splat(f32::NEG_INFINITY);
    for entity in &scene.entities {
        lo = lo.min(entity.min());
        hi = hi.max(entity.max());
    }
    if !lo.is_finite() || !hi.is_finite() || viewport.min_element() <= 0.0 {
        return ViewCamera::default();
    }
    let size = (hi - lo + Vec2::splat(128.0)).max(Vec2::ONE);
    let zoom = (viewport / size).min_element().clamp(MIN_ZOOM, 2.0);
    ViewCamera {
        center: (lo + hi) * 0.5,
        zoom,
    }
}

fn sync_entities(
    mut commands: Commands,
    mut canvas: ResMut<Canvas>,
    workspace: Res<Workspace>,
    mut visuals: Visuals,
    mut clear: ResMut<ClearColor>,
    entities: Query<Entity, (With<CanvasEntity>, Without<GridLine>)>,
) {
    let [r, g, b] = workspace.scene.background;
    clear.0 = Color::srgb(r, g, b);
    if canvas.rendered.as_ref() == Some(&workspace.scene) {
        return;
    }
    for entity in &entities {
        commands.entity(entity).despawn();
    }
    for (i, entity) in workspace.scene.entities.iter().enumerate() {
        let center =
            images::visual_center(entity.position, entity.size, entity.character.is_some());
        commands.spawn((
            visuals.sprite(entity, &workspace.project),
            Transform::from_translation(center.extend(i as f32 * 0.01)),
            CanvasEntity,
        ));
    }
    canvas.rendered = Some(workspace.scene.clone());
}

pub fn refresh(canvas: &mut Canvas) {
    canvas.rendered = None;
}

fn file_drops(
    mut drops: MessageReader<FileDragAndDrop>,
    mut workspace: ResMut<Workspace>,
    mut cache: ResMut<ImageCache>,
    mut canvas: ResMut<Canvas>,
) {
    let paths: Vec<_> = drops
        .read()
        .filter_map(|drop| match drop {
            FileDragAndDrop::DroppedFile { path_buf, .. } => Some(path_buf.clone()),
            _ => None,
        })
        .collect();
    if !paths.is_empty() {
        workspace.import_assets(&paths, &mut cache);
        refresh(&mut canvas);
    }
}

fn shortcuts(
    keys: Res<ButtonInput<KeyCode>>,
    area: Res<UiArea>,
    mut workspace: ResMut<Workspace>,
    mut canvas: ResMut<Canvas>,
    mut view: ResMut<ViewCamera>,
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
    if pressed(KeyCode::KeyV) {
        workspace.tool = Tool::Select;
    }
    if pressed(KeyCode::KeyB) {
        workspace.tool = Tool::Block;
    }
    if pressed(KeyCode::Delete) || pressed(KeyCode::Backspace) {
        workspace.delete_selected();
    }
    if pressed(KeyCode::Escape) {
        canvas.drag = None;
        workspace.selected = None;
    }
    if (pressed(KeyCode::Home) || pressed(KeyCode::KeyF))
        && let Some(rect) = area.viewport
    {
        *view = fit(&workspace.scene, Vec2::new(rect.width(), rect.height()));
    }
    if pressed(KeyCode::F5) && workspace.current.is_some() {
        crate::intro::begin(&workspace, &mut commands, &mut next);
    }

    let step = if shift || !workspace.snap {
        1.0
    } else {
        workspace.scene.grid.max(1.0)
    };
    let mut nudge = Vec2::ZERO;
    for (key, dir) in [
        (KeyCode::ArrowLeft, Vec2::NEG_X),
        (KeyCode::ArrowRight, Vec2::X),
        (KeyCode::ArrowUp, Vec2::Y),
        (KeyCode::ArrowDown, Vec2::NEG_Y),
    ] {
        if pressed(key) {
            nudge += dir * step;
        }
    }
    if nudge != Vec2::ZERO
        && let Some(id) = workspace.selected
        && let Some(entity) = workspace.scene.get_mut(id)
    {
        entity.position += nudge;
    }
}

#[allow(clippy::too_many_arguments)]
fn pointer(
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &GlobalTransform), With<WorldCamera>>,
    mouse: Res<ButtonInput<MouseButton>>,
    scroll: Res<AccumulatedMouseScroll>,
    motion: Res<AccumulatedMouseMotion>,
    area: Res<UiArea>,
    mut view: ResMut<ViewCamera>,
    mut workspace: ResMut<Workspace>,
    mut canvas: ResMut<Canvas>,
) {
    let (camera, transform) = *camera;
    let Some((screen, world)) = view::cursor_world(&window, camera, transform) else {
        canvas.cursor = None;
        canvas.hovered = None;
        return;
    };
    let inside = area.pointer_in_viewport(screen) && workspace.dialog.is_none();
    canvas.cursor = inside.then_some(world);
    canvas.hovered = inside.then(|| workspace.scene.topmost_at(world)).flatten();

    if inside && scroll.delta.y != 0.0 {
        let steps = match scroll.unit {
            MouseScrollUnit::Line => scroll.delta.y,
            MouseScrollUnit::Pixel => scroll.delta.y / 40.0,
        };
        let old = view.zoom;
        let zoom = (old * 1.15_f32.powf(steps)).clamp(MIN_ZOOM, MAX_ZOOM);
        view.center = world - (world - view.center) * (old / zoom);
        view.zoom = zoom;
    }

    let pan_buttons = [MouseButton::Middle, MouseButton::Right];
    if inside && mouse.any_just_pressed(pan_buttons) {
        canvas.panning = true;
    }
    if !mouse.any_pressed(pan_buttons) {
        canvas.panning = false;
    }
    if canvas.panning {
        let zoom = view.zoom;
        view.center -= Vec2::new(motion.delta.x, -motion.delta.y) / zoom;
    }

    if mouse.just_pressed(MouseButton::Left) && inside {
        canvas.drag = begin_drag(&mut workspace, world, view.zoom);
    }
    if mouse.pressed(MouseButton::Left)
        && let Some(drag) = canvas.drag
    {
        update_drag(&mut workspace, drag, world);
    }
    if mouse.just_released(MouseButton::Left)
        && let Some(drag) = canvas.drag.take()
    {
        finish_drag(&mut workspace, drag, world);
    }
}

fn handle_hit(workspace: &Workspace, world: Vec2, zoom: f32) -> Option<(u64, Vec2)> {
    let entity = workspace.scene.get(workspace.selected?)?;
    let corner = Vec2::new(entity.max().x, entity.min().y);
    let reach = HANDLE_PX / zoom;
    ((world - corner).abs().max_element() <= reach)
        .then(|| (entity.id, Vec2::new(entity.min().x, entity.max().y)))
}

fn begin_drag(workspace: &mut Workspace, world: Vec2, zoom: f32) -> Option<Drag> {
    match workspace.tool {
        Tool::Select => {
            if let Some((id, anchor)) = handle_hit(workspace, world, zoom) {
                return Some(Drag::Resize { id, anchor });
            }
            let hit = workspace.scene.topmost_at(world);
            workspace.selected = hit;
            let entity = workspace.scene.get(hit?)?;
            Some(Drag::Move {
                id: entity.id,
                offset: entity.position - world,
            })
        }
        Tool::Block => {
            if workspace.current.is_none() {
                workspace.error(t("create_or_open_a_scene_first"));
                return None;
            }
            Some(Drag::Draw {
                start: workspace.snap_value(world),
            })
        }
    }
}

fn min_size(workspace: &Workspace) -> f32 {
    if workspace.snap && workspace.scene.grid > 0.0 {
        workspace.scene.grid
    } else {
        4.0
    }
}

fn update_drag(workspace: &mut Workspace, drag: Drag, world: Vec2) {
    match drag {
        Drag::Move { id, offset } => {
            let Some(size) = workspace.scene.get(id).map(|e| e.size) else {
                return;
            };
            let min = workspace.snap_value(world + offset - size * 0.5);
            if let Some(entity) = workspace.scene.get_mut(id) {
                entity.position = min + size * 0.5;
            }
        }
        Drag::Resize { id, anchor } => {
            let corner = workspace.snap_value(world);
            let floor = min_size(workspace);
            let size = Vec2::new(
                (corner.x - anchor.x).max(floor),
                (anchor.y - corner.y).max(floor),
            );
            if let Some(entity) = workspace.scene.get_mut(id) {
                entity.size = size;
                entity.position = Vec2::new(anchor.x + size.x * 0.5, anchor.y - size.y * 0.5);
            }
        }
        Drag::Draw { .. } => {}
    }
}

fn draw_rect(workspace: &Workspace, start: Vec2, world: Vec2) -> (Vec2, Vec2) {
    let end = workspace.snap_value(world);
    let floor = min_size(workspace);
    let (x0, x1) = if (end.x - start.x).abs() < floor {
        (start.x, start.x + floor)
    } else {
        (start.x.min(end.x), start.x.max(end.x))
    };
    let (y0, y1) = if (end.y - start.y).abs() < floor {
        (start.y - floor, start.y)
    } else {
        (start.y.min(end.y), start.y.max(end.y))
    };
    let (lo, hi) = (Vec2::new(x0, y0), Vec2::new(x1, y1));
    ((lo + hi) * 0.5, hi - lo)
}

fn finish_drag(workspace: &mut Workspace, drag: Drag, world: Vec2) {
    if let Drag::Draw { start } = drag {
        let (center, size) = draw_rect(workspace, start, world);
        workspace.add_entity(Entity2d::block(center, size));
    }
}

#[derive(Component)]
struct GridLine;

fn sync_grid(
    mut commands: Commands,
    mut canvas: ResMut<Canvas>,
    workspace: Res<Workspace>,
    view: Res<ViewCamera>,
    area: Res<UiArea>,
    lines: Query<Entity, With<GridLine>>,
) {
    let mut step = workspace.scene.grid.max(1.0);
    while step * view.zoom < 8.0 {
        step *= 2.0;
    }
    let key = area
        .viewport
        .filter(|_| workspace.current.is_some())
        .map(|rect| {
            let half = Vec2::new(rect.width(), rect.height()) * 0.5 / view.zoom;
            let lo = ((view.center - half) / step).floor().as_ivec2();
            let hi = ((view.center + half) / step).ceil().as_ivec2();
            GridKey {
                lo,
                hi,
                step: step.to_bits(),
                zoom: view.zoom.to_bits(),
            }
        });
    if canvas.grid == key {
        return;
    }
    for line in &lines {
        commands.entity(line).despawn();
    }
    canvas.grid = key;
    let Some(key) = key else { return };
    let width = 1.0 / view.zoom;
    let (lo, hi) = (key.lo.as_vec2() * step, key.hi.as_vec2() * step);
    let span = hi - lo;
    let mid = (lo + hi) * 0.5;
    let faint = Color::srgba(1.0, 1.0, 1.0, 0.05);
    let axis = Color::srgba(1.0, 1.0, 1.0, 0.18);
    let mut spawn = |color: Color, center: Vec2, size: Vec2| {
        commands.spawn((
            Sprite::from_color(color, size),
            Transform::from_translation(center.extend(-100.0)),
            GridLine,
            CanvasEntity,
        ));
    };
    for i in key.lo.x..=key.hi.x {
        let x = i as f32 * step;
        let color = if i == 0 { axis } else { faint };
        spawn(color, Vec2::new(x, mid.y), Vec2::new(width, span.y));
    }
    for j in key.lo.y..=key.hi.y {
        let y = j as f32 * step;
        let color = if j == 0 { axis } else { faint };
        spawn(color, Vec2::new(mid.x, y), Vec2::new(span.x, width));
    }
}

fn draw_overlay(
    mut gizmos: Gizmos,
    workspace: Res<Workspace>,
    canvas: Res<Canvas>,
    view: Res<ViewCamera>,
) {
    for entity in &workspace.scene.entities {
        if entity.kind == EntityKind::Decor && entity.sprite.is_none() && entity.character.is_none()
        {
            outline(&mut gizmos, entity, Color::srgba(1.0, 1.0, 1.0, 0.15));
        }
    }
    if let Some(entity) = canvas.hovered.and_then(|id| workspace.scene.get(id))
        && workspace.selected != Some(entity.id)
    {
        outline(&mut gizmos, entity, HOVER);
    }
    if let Some(entity) = workspace.selected.and_then(|id| workspace.scene.get(id)) {
        outline(&mut gizmos, entity, SELECT);
        let corner = Vec2::new(entity.max().x, entity.min().y);
        gizmos.rect_2d(
            Isometry2d::from_translation(corner),
            Vec2::splat(HANDLE_PX * 2.0 / view.zoom),
            SELECT,
        );
    }
    if let (Some(Drag::Draw { start }), Some(cursor)) = (canvas.drag, canvas.cursor) {
        let (center, size) = draw_rect(&workspace, start, cursor);
        gizmos.rect_2d(Isometry2d::from_translation(center), size, SELECT);
    }
}

fn outline(gizmos: &mut Gizmos, entity: &Entity2d, color: Color) {
    gizmos.rect_2d(
        Isometry2d::from_translation(entity.position),
        entity.size,
        color,
    );
}
