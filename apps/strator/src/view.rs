use bevy::camera::{CameraOutputMode, Viewport, visibility::RenderLayers};
use bevy::prelude::*;
use bevy::render::render_resource::BlendState;
use bevy::window::PrimaryWindow;
use bevy_egui::{EguiGlobalSettings, PrimaryEguiContext, egui};

pub const MIN_ZOOM: f32 = 0.05;
pub const MAX_ZOOM: f32 = 20.0;

#[derive(Component)]
pub struct WorldCamera;

#[derive(Component)]
pub struct ViewportCamera;

#[derive(Resource, Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct IsoMode(pub bool);

#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct ViewCamera {
    pub center: Vec2,
    pub zoom: f32,
}

impl Default for ViewCamera {
    fn default() -> Self {
        Self {
            center: Vec2::ZERO,
            zoom: 1.0,
        }
    }
}

#[derive(Resource, Default)]
pub struct UiArea {
    pub viewport: Option<egui::Rect>,
    pub keyboard_busy: bool,
    pub pointer_busy: bool,
    pub pointer_over_window: bool,
    pub modal_open: bool,
}

impl UiArea {
    pub fn pointer_in_viewport(&self, cursor: Vec2) -> bool {
        !self.pointer_busy
            && !self.pointer_over_window
            && !self.modal_open
            && self
                .viewport
                .is_some_and(|r| r.contains(egui::pos2(cursor.x, cursor.y)))
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<ViewCamera>()
        .init_resource::<UiArea>()
        .insert_resource(ClearColor(Color::srgb(0.08, 0.09, 0.11)))
        .init_resource::<IsoMode>()
        .add_systems(Startup, spawn_cameras)
        .add_systems(
            PostUpdate,
            (apply_viewport, apply_camera).before(TransformSystems::Propagate),
        );
}

pub fn root_ui(ctx: &egui::Context) -> egui::Ui {
    egui::Ui::new(
        ctx.clone(),
        "root".into(),
        egui::UiBuilder::new()
            .layer_id(egui::LayerId::background())
            .max_rect(ctx.viewport_rect()),
    )
}

pub fn finish_ui(area: &mut UiArea, ctx: &egui::Context, viewport: Option<egui::Rect>) {
    area.viewport = viewport;
    area.keyboard_busy = ctx.egui_wants_keyboard_input();
    area.pointer_busy = ctx.egui_is_using_pointer();
    area.pointer_over_window = ctx
        .pointer_hover_pos()
        .and_then(|pos| ctx.layer_id_at(pos))
        .is_some_and(|layer| layer.order != egui::Order::Background);
}

fn spawn_cameras(mut commands: Commands, mut egui_settings: ResMut<EguiGlobalSettings>) {
    egui_settings.auto_create_primary_context = false;
    commands.spawn((Camera2d, WorldCamera, ViewportCamera));
    commands.spawn((
        PrimaryEguiContext,
        Camera2d,
        RenderLayers::none(),
        Camera {
            order: 1,
            output_mode: CameraOutputMode::Write {
                blend_state: Some(BlendState::ALPHA_BLENDING),
                clear_color: ClearColorConfig::None,
            },
            clear_color: ClearColorConfig::Custom(Color::NONE),
            ..default()
        },
    ));
}

fn apply_viewport(
    area: Res<UiArea>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut cameras: Query<&mut Camera, With<ViewportCamera>>,
) {
    let viewport = area.viewport.and_then(|rect| {
        let scale = window.scale_factor();
        let max = UVec2::new(window.physical_width(), window.physical_height());
        let min = (Vec2::new(rect.min.x, rect.min.y) * scale)
            .as_uvec2()
            .min(max);
        let end = (Vec2::new(rect.max.x, rect.max.y) * scale)
            .as_uvec2()
            .min(max);
        let size = end.saturating_sub(min);
        (size.x > 0 && size.y > 0).then(|| Viewport {
            physical_position: min,
            physical_size: size,
            ..default()
        })
    });
    for mut camera in &mut cameras {
        let same = match (&camera.viewport, &viewport) {
            (Some(a), Some(b)) => {
                a.physical_position == b.physical_position && a.physical_size == b.physical_size
            }
            (None, None) => true,
            _ => false,
        };
        if !same {
            camera.viewport = viewport.clone();
        }
    }
}

fn apply_camera(
    view: Res<ViewCamera>,
    iso: Res<IsoMode>,
    camera: Single<(&mut Camera, &mut Transform, &mut Projection), With<WorldCamera>>,
) {
    let (mut camera, mut transform, mut projection) = camera.into_inner();
    if camera.is_active == iso.0 {
        camera.is_active = !iso.0;
    }
    transform.translation = view.center.extend(transform.translation.z);
    if let Projection::Orthographic(ortho) = &mut *projection {
        let scale = 1.0 / view.zoom.clamp(MIN_ZOOM, MAX_ZOOM);
        if ortho.scale != scale {
            ortho.scale = scale;
        }
    }
}

pub fn cursor_world(
    window: &Window,
    camera: &Camera,
    transform: &GlobalTransform,
) -> Option<(Vec2, Vec2)> {
    let cursor = window.cursor_position()?;
    let world = camera.viewport_to_world_2d(transform, cursor).ok()?;
    Some((cursor, world))
}
