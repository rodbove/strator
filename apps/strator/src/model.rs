use std::collections::HashMap;

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::RenderLayers;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use strator_library::character::CharacterLook;
use strator_library::model::{self, BONE_COUNT, Bone, MODEL_HEIGHT};
use strator_library::motion::{self, Motion, MotionRef, Pose};
use strator_project::MotionLibrary;

#[derive(Resource, Default)]
pub struct Palette3d {
    cube: Option<Handle<Mesh>>,
    rounded: HashMap<[u16; 3], Handle<Mesh>>,
    materials: HashMap<[u8; 3], Handle<StandardMaterial>>,
}

#[derive(Component)]
pub struct Rig {
    bones: [Entity; BONE_COUNT],
}

const BLEND_TIME: f32 = 0.12;

#[derive(Component, Debug, Clone)]
pub struct Animator {
    current: MotionRef,
    time: f32,
    from: Option<Pose>,
    blend: f32,
    last: Pose,
}

impl Animator {
    pub fn new(motion: MotionRef, offset: f32) -> Self {
        Self {
            current: motion,
            time: offset,
            from: None,
            blend: 1.0,
            last: Pose::default(),
        }
    }

    pub fn play(&mut self, motion: MotionRef) {
        if motion != self.current {
            self.from = Some(self.last);
            self.blend = 0.0;
            self.time = 0.0;
            self.current = motion;
        }
    }

    pub fn current(&self) -> &MotionRef {
        &self.current
    }

    pub fn finished(&self, library: &MotionLibrary) -> bool {
        let motion = resolve(&self.current, library);
        !motion.looping && self.time >= motion.duration()
    }

    pub fn update(&mut self, dt: f32, rate: f32, library: &MotionLibrary) -> Pose {
        self.time += dt * rate;
        self.blend = (self.blend + dt / BLEND_TIME).min(1.0);
        let pose = resolve(&self.current, library).sample(self.time);
        let pose = match self.from {
            Some(from) if self.blend < 1.0 => from.lerp(&pose, self.blend),
            _ => {
                self.from = None;
                pose
            }
        };
        self.last = pose;
        pose
    }
}

pub fn resolve<'a>(motion: &MotionRef, library: &'a MotionLibrary) -> &'a Motion {
    let found = match motion {
        MotionRef::Builtin(id) => motion::builtin(id),
        MotionRef::Project(id) => library.get(*id),
    };
    found
        .or_else(|| motion::builtin("idle"))
        .expect("idle is a built-in motion")
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Palette3d>();
}

fn quantize(color: [f32; 3]) -> [u8; 3] {
    color.map(|c| (c.clamp(0.0, 1.0) * 255.0).round() as u8)
}

impl Palette3d {
    pub fn cube(&mut self, meshes: &mut Assets<Mesh>) -> Handle<Mesh> {
        self.cube
            .get_or_insert_with(|| meshes.add(Cuboid::new(1.0, 1.0, 1.0)))
            .clone()
    }

    pub fn rounded(&mut self, meshes: &mut Assets<Mesh>, size: Vec3) -> Handle<Mesh> {
        let key = size
            .to_array()
            .map(|v| (v * 1000.0).round().clamp(1.0, 65535.0) as u16);
        self.rounded
            .entry(key)
            .or_insert_with(|| {
                let size = Vec3::from_array(key.map(|v| v as f32 / 1000.0));
                meshes.add(rounded_box(size))
            })
            .clone()
    }

    pub fn material(
        &mut self,
        materials: &mut Assets<StandardMaterial>,
        rgb: [u8; 3],
    ) -> Handle<StandardMaterial> {
        self.materials
            .entry(rgb)
            .or_insert_with(|| {
                let [r, g, b] = rgb;
                materials.add(StandardMaterial {
                    base_color: Color::srgb_u8(r, g, b),
                    perceptual_roughness: 0.9,
                    reflectance: 0.2,
                    ..default()
                })
            })
            .clone()
    }

    pub fn material_rgb(
        &mut self,
        materials: &mut Assets<StandardMaterial>,
        color: [f32; 3],
    ) -> Handle<StandardMaterial> {
        self.material(materials, quantize(color))
    }
}

const ROUND_SEGMENTS: usize = 3;

fn rounded_box(size: Vec3) -> Mesh {
    let half = size * 0.5;
    let radius = (size.min_element() * 0.35).min(0.035);
    let inner = half - Vec3::splat(radius);
    let samples = |h: f32, r: f32| -> Vec<f32> {
        let mut values = Vec::with_capacity(ROUND_SEGMENTS * 2 + 2);
        for k in (1..=ROUND_SEGMENTS).rev() {
            let angle = std::f32::consts::FRAC_PI_4 * k as f32 / ROUND_SEGMENTS as f32;
            values.push(-(h - r) - r * angle.tan());
        }
        values.push(-(h - r));
        values.push(h - r);
        for k in 1..=ROUND_SEGMENTS {
            let angle = std::f32::consts::FRAC_PI_4 * k as f32 / ROUND_SEGMENTS as f32;
            values.push((h - r) + r * angle.tan());
        }
        values
    };
    let faces = [
        (Vec3::X, Vec3::Y, Vec3::Z),
        (Vec3::NEG_X, Vec3::Z, Vec3::Y),
        (Vec3::Y, Vec3::Z, Vec3::X),
        (Vec3::NEG_Y, Vec3::X, Vec3::Z),
        (Vec3::Z, Vec3::X, Vec3::Y),
        (Vec3::NEG_Z, Vec3::Y, Vec3::X),
    ];
    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut normals: Vec<[f32; 3]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();
    for (n, u, v) in faces {
        let us = samples(u.abs().dot(half), radius);
        let vs = samples(v.abs().dot(half), radius);
        let depth = n.abs().dot(half);
        let base = positions.len() as u32;
        for &b in &vs {
            for &a in &us {
                let point = u * a + v * b + n * depth;
                let clamped = point.clamp(-inner, inner);
                let normal = (point - clamped).normalize_or(n);
                positions.push((clamped + normal * radius).to_array());
                normals.push(normal.to_array());
            }
        }
        let row = us.len() as u32;
        for j in 0..vs.len() as u32 - 1 {
            for i in 0..row - 1 {
                let a = base + j * row + i;
                let b = a + 1;
                let c = a + row + 1;
                let d = a + row;
                indices.extend([a, b, c, a, c, d]);
            }
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_indices(Indices::U32(indices))
}

pub fn box_bundle(
    palette: &mut Palette3d,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    center: Vec3,
    size: Vec3,
    color: [f32; 3],
) -> impl Bundle {
    (
        Mesh3d(palette.cube(meshes)),
        MeshMaterial3d(palette.material_rgb(materials, color)),
        Transform::from_translation(center).with_scale(size.max(Vec3::splat(0.001))),
    )
}

pub fn feet_transform(center: Vec3, size: Vec3, yaw: f32) -> Transform {
    let feet = Vec3::new(center.x, center.y - size.y * 0.5, center.z);
    Transform::from_translation(feet)
        .with_rotation(Quat::from_rotation_y(yaw))
        .with_scale(Vec3::splat(size.y / MODEL_HEIGHT * 1.02))
}

pub fn spawn_character(
    commands: &mut Commands,
    palette: &mut Palette3d,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    look: &CharacterLook,
    transform: Transform,
    layers: &RenderLayers,
) -> Entity {
    let root = commands
        .spawn((transform, Visibility::default(), layers.clone()))
        .id();
    let mut bones = [root; BONE_COUNT];
    for bone in Bone::ALL {
        let pivot = Vec3::from_array(bone.local_pivot());
        let entity = commands
            .spawn((
                Transform::from_translation(pivot),
                Visibility::default(),
                layers.clone(),
            ))
            .id();
        let parent = bone.parent().map_or(root, |p| bones[p.index()]);
        commands.entity(parent).add_child(entity);
        bones[bone.index()] = entity;
    }
    for piece in model::pieces(look) {
        let material = palette.material(materials, piece.color);
        let child = commands
            .spawn((
                Mesh3d(palette.rounded(meshes, Vec3::from_array(piece.size))),
                MeshMaterial3d(material),
                Transform::from_translation(Vec3::from_array(piece.center)),
                layers.clone(),
            ))
            .id();
        commands.entity(bones[piece.bone.index()]).add_child(child);
    }
    commands.entity(root).insert(Rig { bones });
    root
}

pub fn apply_pose(rig: &Rig, pose: &Pose, transforms: &mut Query<&mut Transform>) {
    for bone in Bone::ALL {
        let Ok(mut transform) = transforms.get_mut(rig.bones[bone.index()]) else {
            continue;
        };
        let [x, y, z] = pose.bones[bone.index()].map(f32::to_radians);
        transform.rotation = Quat::from_euler(EulerRot::XYZ, x, y, z);
        if bone == Bone::Hips {
            transform.translation = Vec3::from_array(bone.local_pivot()) + Vec3::Y * pose.lift;
        }
    }
}
