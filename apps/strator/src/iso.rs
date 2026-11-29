use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};

use bevy::camera::ScalingMode;
use bevy::camera::visibility::RenderLayers;
use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseScrollUnit};
use bevy::light::CascadeShadowConfigBuilder;
use bevy::prelude::*;

use crate::view::{IsoMode, UiArea, ViewportCamera};

pub const PITCH: f32 = 0.615_479_7;
const DISTANCE: f32 = 60.0;
const MIN_HEIGHT: f32 = 3.0;
const MAX_HEIGHT: f32 = 80.0;

#[derive(Component)]
pub struct IsoCamera;

#[derive(Component)]
struct Sun;

#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct IsoView {
    pub focus: Vec3,
    pub height: f32,
    pub turn: i32,
    pub yaw: f32,
}

impl Default for IsoView {
    fn default() -> Self {
        Self {
            focus: Vec3::ZERO,
            height: 16.0,
            turn: 0,
            yaw: FRAC_PI_4,
        }
    }
}

impl IsoView {
    pub fn target_yaw(&self) -> f32 {
        FRAC_PI_4 + self.turn as f32 * FRAC_PI_2
    }

    pub fn offset(&self) -> Vec3 {
        let (sy, cy) = self.yaw.sin_cos();
        let (sp, cp) = PITCH.sin_cos();
        Vec3::new(sy * cp, sp, cy * cp)
    }

    pub fn forward(&self) -> Vec2 {
        let offset = self.offset();
        -Vec2::new(offset.x, offset.z).normalize_or_zero()
    }

    pub fn right(&self) -> Vec2 {
        let f = self.forward();
        Vec2::new(-f.y, f.x)
    }

    pub fn rotate(&mut self, steps: i32) {
        self.turn = (self.turn + steps).rem_euclid(4);
    }
}

#[derive(Resource, Default)]
pub struct IsoDrag {
    panning: bool,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<IsoView>()
        .init_resource::<IsoDrag>()
        .insert_resource(GlobalAmbientLight {
            color: Color::srgb(0.9, 0.93, 1.0),
            brightness: 900.0,
            affects_lightmapped_meshes: true,
        })
        .add_systems(Startup, spawn)
        .add_systems(PostUpdate, apply.before(TransformSystems::Propagate));
}

fn spawn(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        Camera {
            is_active: false,
            ..default()
        },
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: scaling(IsoView::default().height),
            near: -200.0,
            far: 400.0,
            ..OrthographicProjection::default_3d()
        }),
        Transform::default(),
        IsoCamera,
        ViewportCamera,
    ));
    commands.spawn((
        DirectionalLight {
            illuminance: 9000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        CascadeShadowConfigBuilder {
            num_cascades: 1,
            maximum_distance: 120.0,
            ..default()
        }
        .build(),
        Transform::from_xyz(4.0, 10.0, 6.0).looking_at(Vec3::ZERO, Vec3::Y),
        RenderLayers::layer(0)
            .with(crate::preview3d::PREVIEW_LAYERS[0])
            .with(crate::preview3d::PREVIEW_LAYERS[1]),
        Sun,
    ));
}

fn apply(
    time: Res<Time>,
    iso: Res<IsoMode>,
    mut view: ResMut<IsoView>,
    camera: Single<(&mut Camera, &mut Transform, &mut Projection), With<IsoCamera>>,
) {
    let (mut camera, mut transform, mut projection) = camera.into_inner();
    if camera.is_active != iso.0 {
        camera.is_active = iso.0;
    }
    if !iso.0 {
        return;
    }
    let target = view.target_yaw();
    let mut delta = (target - view.yaw).rem_euclid(std::f32::consts::TAU);
    if delta > std::f32::consts::PI {
        delta -= std::f32::consts::TAU;
    }
    let blend = 1.0 - (-14.0 * time.delta_secs()).exp();
    view.yaw = if delta.abs() < 1e-3 {
        target
    } else {
        view.yaw + delta * blend
    };
    let eye = view.focus + view.offset() * DISTANCE;
    *transform = Transform::from_translation(eye).looking_at(view.focus, Vec3::Y);
    if let Projection::Orthographic(ortho) = &mut *projection
        && !matches!(ortho.scaling_mode, ScalingMode::AutoMin { min_height, .. } if min_height == view.height)
    {
        ortho.scaling_mode = scaling(view.height);
    }
}

fn scaling(size: f32) -> ScalingMode {
    ScalingMode::AutoMin {
        min_width: size,
        min_height: size,
    }
}

pub fn cursor_ray(
    window: &Window,
    camera: &Camera,
    transform: &GlobalTransform,
) -> Option<(Vec2, Ray3d)> {
    let cursor = window.cursor_position()?;
    let ray = camera.viewport_to_world(transform, cursor).ok()?;
    Some((cursor, ray))
}

pub fn ray_plane(ray: Ray3d, height: f32) -> Option<Vec3> {
    let dir = *ray.direction;
    if dir.y.abs() < 1e-6 {
        return None;
    }
    let t = (height - ray.origin.y) / dir.y;
    (t >= 0.0).then(|| ray.origin + dir * t)
}

#[allow(clippy::too_many_arguments)]
pub fn camera_controls(
    keys: &ButtonInput<KeyCode>,
    mouse: &ButtonInput<MouseButton>,
    scroll: &AccumulatedMouseScroll,
    motion: &AccumulatedMouseMotion,
    area: &UiArea,
    window: &Window,
    view: &mut IsoView,
    drag: &mut IsoDrag,
    allow_pan: bool,
    keyboard_free: bool,
) {
    let cursor = window.cursor_position();
    let inside = cursor.is_some_and(|c| area.pointer_in_viewport(c));
    if keyboard_free {
        if keys.just_pressed(KeyCode::KeyQ) {
            view.rotate(-1);
        }
        if keys.just_pressed(KeyCode::KeyE) {
            view.rotate(1);
        }
    }
    if inside && scroll.delta.y != 0.0 {
        let steps = match scroll.unit {
            MouseScrollUnit::Line => scroll.delta.y,
            MouseScrollUnit::Pixel => scroll.delta.y / 40.0,
        };
        view.height = (view.height * 1.15_f32.powf(-steps)).clamp(MIN_HEIGHT, MAX_HEIGHT);
    }
    let buttons = [MouseButton::Middle, MouseButton::Right];
    if allow_pan && inside && mouse.any_just_pressed(buttons) {
        drag.panning = true;
    }
    if !mouse.any_pressed(buttons) {
        drag.panning = false;
    }
    if drag.panning {
        let pixels = area.viewport.map_or(1.0, |r| r.height().max(1.0));
        let units = view.height / pixels;
        let right = view.right();
        let forward = view.forward();
        let ground_up = units / PITCH.sin();
        let delta = -right * motion.delta.x * units + forward * motion.delta.y * ground_up;
        view.focus += Vec3::new(delta.x, 0.0, delta.y);
    }
}
