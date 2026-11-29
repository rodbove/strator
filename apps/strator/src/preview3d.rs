use bevy::camera::visibility::RenderLayers;
use bevy::camera::{RenderTarget, ScalingMode};
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;
use bevy_egui::{EguiContexts, EguiTextureHandle, egui};
use strator_library::character::CharacterLook;
use strator_library::motion::{Motion, MotionRef};

use crate::editor3d::Workspace3d;
use crate::model::{self, Palette3d, Rig};

pub const PREVIEW_LAYERS: [usize; 2] = [1, 2];
const WIDTH: u32 = 256;
const HEIGHT: u32 = 384;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PreviewSlot {
    Character = 0,
    Motion = 1,
}

impl PreviewSlot {
    const ALL: [PreviewSlot; 2] = [PreviewSlot::Character, PreviewSlot::Motion];

    fn place(self) -> Vec3 {
        Vec3::new(self as usize as f32 * 50.0, -1000.0, 0.0)
    }

    fn layers(self) -> RenderLayers {
        RenderLayers::layer(PREVIEW_LAYERS[self as usize])
    }
}

#[derive(Component)]
struct PreviewCamera(PreviewSlot);

#[derive(Default)]
struct SlotState {
    image: Handle<Image>,
    texture: Option<egui::TextureId>,
    look: Option<CharacterLook>,
    root: Option<Entity>,
    time: f32,
}

#[derive(Resource, Default)]
pub struct ModelPreview {
    slots: [SlotState; 2],
}

impl ModelPreview {
    pub fn show(&self, slot: PreviewSlot, look: &CharacterLook) -> Option<egui::TextureId> {
        let state = &self.slots[slot as usize];
        state.texture.filter(|_| state.look.as_ref() == Some(look))
    }

    pub fn aspect(&self) -> f32 {
        WIDTH as f32 / HEIGHT as f32
    }
}

struct Wanted {
    look: CharacterLook,
    motion: Motion,
    time: Option<f32>,
    yaw: Option<f32>,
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
    for slot in PreviewSlot::ALL {
        let image = Image::new_target_texture(WIDTH, HEIGHT, TextureFormat::Rgba8UnormSrgb, None);
        let handle = images.add(image);
        preview.slots[slot as usize].image = handle.clone();
        let place = slot.place();
        commands.spawn((
            Camera3d::default(),
            Camera {
                order: -1 - slot as isize,
                is_active: false,
                clear_color: ClearColorConfig::Custom(Color::srgb(0.16, 0.17, 0.2)),
                ..default()
            },
            RenderTarget::Image(handle.into()),
            Projection::Orthographic(OrthographicProjection {
                scaling_mode: ScalingMode::Fixed {
                    width: 1.4,
                    height: 2.1,
                },
                ..OrthographicProjection::default_3d()
            }),
            Transform::from_translation(place + Vec3::new(0.0, 1.2, 6.0))
                .looking_at(place + Vec3::Y * 0.93, Vec3::Y),
            slot.layers(),
            PreviewCamera(slot),
        ));
    }
}

fn wanted(ws: &Workspace3d, slot: PreviewSlot) -> Option<Wanted> {
    match slot {
        PreviewSlot::Character => {
            let look = ws
                .target_look()
                .filter(|_| ws.library_open || ws.selected.is_some())?;
            let motion = ws
                .previewed_motion()
                .cloned()
                .unwrap_or_else(|| MotionRef::Builtin("idle".into()));
            Some(Wanted {
                look,
                motion: ws.motion(&motion).clone(),
                time: None,
                yaw: None,
            })
        }
        PreviewSlot::Motion => {
            let edit = ws.motion_edit.as_ref()?;
            let motion = ws.motions.get(edit.id)?.clone();
            let look = ws.target_look().or_else(|| ws.selected_look());
            Some(Wanted {
                look: look.unwrap_or_default(),
                motion,
                time: Some(edit.time),
                yaw: Some(edit.yaw),
            })
        }
    }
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
    mut cameras: Query<(&mut Camera, &PreviewCamera)>,
    rigs: Query<&Rig>,
    mut transforms: Query<&mut Transform>,
) {
    for slot in PreviewSlot::ALL {
        let wanted = workspace.as_deref().and_then(|ws| wanted(ws, slot));
        for (mut camera, owner) in &mut cameras {
            if owner.0 == slot && camera.is_active != wanted.is_some() {
                camera.is_active = wanted.is_some();
            }
        }
        let state = &mut preview.slots[slot as usize];
        if state.texture.is_none() {
            let handle = state.image.clone();
            state.texture = Some(contexts.add_image(EguiTextureHandle::Weak(handle.id())));
        }
        let look = wanted.as_ref().map(|w| w.look);
        if look != state.look {
            if let Some(root) = state.root.take() {
                commands.entity(root).despawn();
            }
            state.root = look.map(|look| {
                model::spawn_character(
                    &mut commands,
                    &mut palette,
                    &mut meshes,
                    &mut materials,
                    &look,
                    Transform::from_translation(slot.place()),
                    &slot.layers(),
                )
            });
            state.look = look;
        }
        let (Some(root), Some(wanted)) = (state.root, wanted) else {
            continue;
        };
        state.time += time.delta_secs();
        let yaw = wanted
            .yaw
            .unwrap_or_else(|| 0.5 + (state.time * 0.6).sin() * 0.6);
        if let Ok(mut transform) = transforms.get_mut(root) {
            transform.rotation = Quat::from_rotation_y(yaw);
        }
        if let Ok(rig) = rigs.get(root) {
            let pose = wanted.motion.sample(wanted.time.unwrap_or(state.time));
            model::apply_pose(rig, &pose, &mut transforms);
        }
    }
}
