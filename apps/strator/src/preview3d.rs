use bevy::camera::visibility::RenderLayers;
use bevy::camera::{RenderTarget, ScalingMode};
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;
use bevy_egui::{EguiContexts, EguiTextureHandle, egui};
use strator_library::character::CharacterLook;

use crate::editor3d::Workspace3d;
use crate::model::{self, Palette3d, Pose, Rig};

pub const PREVIEW_LAYER: usize = 1;
const WIDTH: u32 = 256;
const HEIGHT: u32 = 384;
const PLACE: Vec3 = Vec3::new(0.0, -1000.0, 0.0);

#[derive(Component)]
struct PreviewCamera;

#[derive(Resource, Default)]
pub struct ModelPreview {
    image: Handle<Image>,
    texture: Option<egui::TextureId>,
    look: Option<CharacterLook>,
    root: Option<Entity>,
    time: f32,
}

impl ModelPreview {
    pub fn show(&self, look: &CharacterLook) -> Option<egui::TextureId> {
        self.texture.filter(|_| self.look.as_ref() == Some(look))
    }

    pub fn aspect(&self) -> f32 {
        WIDTH as f32 / HEIGHT as f32
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<ModelPreview>()
        .add_systems(Startup, spawn)
        .add_systems(Update, update);
}

fn spawn(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut preview: ResMut<ModelPreview>,
) {
    let image = Image::new_target_texture(WIDTH, HEIGHT, TextureFormat::Rgba8UnormSrgb, None);
    preview.image = images.add(image);
    commands.spawn((
        Camera3d::default(),
        Camera {
            order: -1,
            is_active: false,
            clear_color: ClearColorConfig::Custom(Color::srgb(0.16, 0.17, 0.2)),
            ..default()
        },
        RenderTarget::Image(preview.image.clone().into()),
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::Fixed {
                width: 1.4,
                height: 2.1,
            },
            ..OrthographicProjection::default_3d()
        }),
        Transform::from_translation(PLACE + Vec3::new(0.0, 1.2, 6.0))
            .looking_at(PLACE + Vec3::Y * 0.93, Vec3::Y),
        RenderLayers::layer(PREVIEW_LAYER),
        PreviewCamera,
    ));
}

#[allow(clippy::too_many_arguments)]
fn update(
    mut commands: Commands,
    mut contexts: EguiContexts,
    time: Res<Time>,
    workspace: Option<Res<Workspace3d>>,
    mut preview: ResMut<ModelPreview>,
    mut palette: ResMut<Palette3d>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut camera: Single<&mut Camera, With<PreviewCamera>>,
    rigs: Query<&Rig>,
    mut transforms: Query<&mut Transform>,
) {
    let wanted = workspace
        .as_ref()
        .filter(|ws| ws.library_open || ws.selected.is_some())
        .and_then(|ws| ws.target_look());
    if camera.is_active != wanted.is_some() {
        camera.is_active = wanted.is_some();
    }
    if preview.texture.is_none() {
        let handle = preview.image.clone();
        preview.texture = Some(contexts.add_image(EguiTextureHandle::Weak(handle.id())));
    }
    if wanted != preview.look {
        if let Some(root) = preview.root.take() {
            commands.entity(root).despawn();
        }
        preview.root = wanted.map(|look| {
            model::spawn_character(
                &mut commands,
                &mut palette,
                &mut meshes,
                &mut materials,
                &look,
                Transform::from_translation(PLACE),
                &RenderLayers::layer(PREVIEW_LAYER),
            )
        });
        preview.look = wanted;
    }
    let Some(root) = preview.root else { return };
    preview.time += time.delta_secs();
    let yaw = 0.5 + (preview.time * 0.6).sin() * 0.6;
    if let Ok(mut transform) = transforms.get_mut(root) {
        transform.rotation = Quat::from_rotation_y(yaw);
    }
    if let Ok(rig) = rigs.get(root) {
        model::apply_pose(rig, Pose::Idle, preview.time, &mut transforms);
    }
}
