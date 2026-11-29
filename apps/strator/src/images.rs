use std::collections::{HashMap, HashSet};

use bevy::asset::RenderAssetUsages;
use bevy::ecs::system::SystemParam;
use bevy::image::{CompressedImageFormats, ImageSampler, ImageType};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use strator_library::character::{
    BODY_HEIGHT, CharacterLook, FRAME_COUNT, FRAME_HEIGHT, FRAME_WIDTH, SHEET_WIDTH,
};
use strator_project::{Entity2d, Project};

#[derive(Resource, Default)]
pub struct ImageCache {
    handles: HashMap<String, Handle<Image>>,
    failed: HashSet<String>,
}

#[derive(Resource, Default)]
pub struct CharacterSheets {
    sheets: HashMap<CharacterLook, Handle<Image>>,
    layout: Option<Handle<TextureAtlasLayout>>,
}

#[derive(SystemParam)]
pub struct Visuals<'w> {
    pub cache: ResMut<'w, ImageCache>,
    pub sheets: ResMut<'w, CharacterSheets>,
    pub images: ResMut<'w, Assets<Image>>,
    pub layouts: ResMut<'w, Assets<TextureAtlasLayout>>,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<ImageCache>()
        .init_resource::<CharacterSheets>();
}

pub fn character_scale(size: Vec2) -> f32 {
    size.y / BODY_HEIGHT as f32
}

pub fn visual_center(center: Vec2, size: Vec2, character: bool) -> Vec2 {
    if !character {
        return center;
    }
    let scale = character_scale(size);
    Vec2::new(
        center.x,
        center.y - size.y * 0.5 + FRAME_HEIGHT as f32 * 0.5 * scale,
    )
}

impl Visuals<'_> {
    pub fn asset(&mut self, project: &Project, name: &str) -> Option<Handle<Image>> {
        self.cache.get(project, name, &mut self.images)
    }

    pub fn asset_size(&mut self, project: &Project, name: &str) -> Option<Vec2> {
        let handle = self.asset(project, name)?;
        self.images.get(&handle).map(|image| image.size_f32())
    }

    pub fn character_sheet(&mut self, look: &CharacterLook) -> Handle<Image> {
        if let Some(handle) = self.sheets.sheets.get(look) {
            return handle.clone();
        }
        if self.sheets.sheets.len() >= 512 {
            self.sheets.sheets.clear();
        }
        let mut image = Image::new(
            Extent3d {
                width: SHEET_WIDTH,
                height: FRAME_HEIGHT,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            look.sheet(),
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::default(),
        );
        image.sampler = ImageSampler::nearest();
        let handle = self.images.add(image);
        self.sheets.sheets.insert(*look, handle.clone());
        handle
    }

    fn layout(&mut self) -> Handle<TextureAtlasLayout> {
        if let Some(layout) = &self.sheets.layout {
            return layout.clone();
        }
        let layout = self.layouts.add(TextureAtlasLayout::from_grid(
            UVec2::new(FRAME_WIDTH, FRAME_HEIGHT),
            FRAME_COUNT,
            1,
            None,
            None,
        ));
        self.sheets.layout = Some(layout.clone());
        layout
    }

    pub fn sprite(&mut self, entity: &Entity2d, project: &Project) -> Sprite {
        let [r, g, b] = entity.color;
        let color = Color::srgb(r, g, b);
        if let Some(look) = &entity.character {
            let scale = character_scale(entity.size);
            return Sprite {
                image: self.character_sheet(look),
                texture_atlas: Some(TextureAtlas {
                    layout: self.layout(),
                    index: 0,
                }),
                color,
                custom_size: Some(Vec2::new(FRAME_WIDTH as f32, FRAME_HEIGHT as f32) * scale),
                ..default()
            };
        }
        match entity
            .sprite
            .as_deref()
            .and_then(|name| self.asset(project, name))
        {
            Some(image) => Sprite {
                image,
                color,
                custom_size: Some(entity.size),
                ..default()
            },
            None => Sprite::from_color(color, entity.size),
        }
    }
}

impl ImageCache {
    pub fn get(
        &mut self,
        project: &Project,
        name: &str,
        images: &mut Assets<Image>,
    ) -> Option<Handle<Image>> {
        if let Some(handle) = self.handles.get(name) {
            return Some(handle.clone());
        }
        if self.failed.contains(name) {
            return None;
        }
        match load(project, name) {
            Ok(image) => {
                let handle = images.add(image);
                self.handles.insert(name.to_string(), handle.clone());
                Some(handle)
            }
            Err(e) => {
                warn!("cannot load asset {name}: {e}");
                self.failed.insert(name.to_string());
                None
            }
        }
    }

    pub fn forget(&mut self, name: &str) {
        self.handles.remove(name);
        self.failed.remove(name);
    }

    pub fn clear(&mut self) {
        self.handles.clear();
        self.failed.clear();
    }
}

fn load(project: &Project, name: &str) -> Result<Image, String> {
    let path = project.asset_path(name);
    let bytes = std::fs::read(&path).map_err(|e| e.to_string())?;
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    Image::from_buffer(
        &bytes,
        ImageType::Extension(&ext),
        CompressedImageFormats::NONE,
        true,
        ImageSampler::nearest(),
        RenderAssetUsages::default(),
    )
    .map_err(|e| e.to_string())
}
