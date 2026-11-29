use std::fs;
use std::path::{Path, PathBuf};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::error::invalid;
use crate::{
    CHARACTERS_FILE, CharacterLibrary, MOTIONS_FILE, MotionLibrary, ProjectError, STARTUP_FILE,
    Scene2d, Scene3d, Startup, validate_name,
};

pub const MANIFEST_FILE: &str = "strator.json";
pub const SCENES_DIR: &str = "scenes";
pub const ASSETS_DIR: &str = "assets";
const SCENE_EXT: &str = "json";
const IMAGE_EXTS: [&str; 3] = ["png", "jpg", "jpeg"];
const FORMAT_VERSION: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProjectKind {
    #[serde(rename = "2d")]
    TwoD,
    #[serde(rename = "3d")]
    ThreeD,
}

impl ProjectKind {
    pub fn label(self) -> &'static str {
        match self {
            ProjectKind::TwoD => "2D",
            ProjectKind::ThreeD => "3D",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Manifest {
    pub name: String,
    pub kind: ProjectKind,
    pub format: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_scene: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Project {
    root: PathBuf,
    pub manifest: Manifest,
}

impl Project {
    pub fn create(parent: &Path, name: &str, kind: ProjectKind) -> Result<Self, ProjectError> {
        let name = validate_name(name)?;
        let root = parent.join(name);
        if root.exists() && fs::read_dir(&root)?.next().is_some() {
            return Err(invalid(format!(
                "folder {} already exists and is not empty",
                root.display()
            )));
        }
        fs::create_dir_all(root.join(SCENES_DIR))?;
        fs::create_dir_all(root.join(ASSETS_DIR))?;
        let mut project = Self {
            root,
            manifest: Manifest {
                name: name.to_string(),
                kind,
                format: FORMAT_VERSION,
                start_scene: None,
            },
        };
        match kind {
            ProjectKind::TwoD => project.save_scene("Main", &Scene2d::starter())?,
            ProjectKind::ThreeD => project.save_scene("Main", &Scene3d::starter())?,
        }
        project.manifest.start_scene = Some("Main".into());
        project.save_manifest()?;
        Ok(project)
    }

    pub fn open(root: &Path) -> Result<Self, ProjectError> {
        let text = fs::read_to_string(root.join(MANIFEST_FILE)).map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                invalid(format!("{} has no {MANIFEST_FILE}", root.display()))
            } else {
                e.into()
            }
        })?;
        let manifest: Manifest = serde_json::from_str(&text)?;
        if manifest.format > FORMAT_VERSION {
            return Err(invalid(format!(
                "project format {} is newer than this editor supports ({FORMAT_VERSION})",
                manifest.format
            )));
        }
        fs::create_dir_all(root.join(SCENES_DIR))?;
        fs::create_dir_all(root.join(ASSETS_DIR))?;
        Ok(Self {
            root: root.to_path_buf(),
            manifest,
        })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn name(&self) -> &str {
        &self.manifest.name
    }

    pub fn kind(&self) -> ProjectKind {
        self.manifest.kind
    }

    pub fn save_manifest(&self) -> Result<(), ProjectError> {
        write_json(&self.root.join(MANIFEST_FILE), &self.manifest)
    }

    pub fn load_characters(&self) -> Result<CharacterLibrary, ProjectError> {
        read_json_or_default(&self.root.join(CHARACTERS_FILE))
    }

    pub fn save_characters(&self, library: &CharacterLibrary) -> Result<(), ProjectError> {
        write_json(&self.root.join(CHARACTERS_FILE), library)
    }

    pub fn scenes(&self) -> Result<Vec<String>, ProjectError> {
        let mut names = list_files(&self.root.join(SCENES_DIR), |ext| ext == SCENE_EXT)?
            .into_iter()
            .filter_map(|file| file.strip_suffix(".json").map(str::to_string))
            .collect::<Vec<_>>();
        names.sort_by_key(|n| n.to_lowercase());
        Ok(names)
    }

    fn scene_path(&self, name: &str) -> PathBuf {
        self.root
            .join(SCENES_DIR)
            .join(format!("{name}.{SCENE_EXT}"))
    }

    pub fn load_scene<T: DeserializeOwned>(&self, name: &str) -> Result<T, ProjectError> {
        let text = fs::read_to_string(self.scene_path(validate_name(name)?))?;
        Ok(serde_json::from_str(&text)?)
    }

    pub fn save_scene<T: Serialize>(&self, name: &str, scene: &T) -> Result<(), ProjectError> {
        write_json(&self.scene_path(validate_name(name)?), scene)
    }

    pub fn create_scene(&mut self, name: &str) -> Result<String, ProjectError> {
        let name = validate_name(name)?.to_string();
        if self.scene_path(&name).exists() {
            return Err(invalid(format!("scene '{name}' already exists")));
        }
        match self.kind() {
            ProjectKind::TwoD => self.save_scene(&name, &Scene2d::default())?,
            ProjectKind::ThreeD => self.save_scene(&name, &Scene3d::default())?,
        }
        if self.manifest.start_scene.is_none() {
            self.manifest.start_scene = Some(name.clone());
            self.save_manifest()?;
        }
        Ok(name)
    }

    pub fn rename_scene(&mut self, from: &str, to: &str) -> Result<String, ProjectError> {
        let to = validate_name(to)?.to_string();
        if from == to {
            return Ok(to);
        }
        if self.scene_path(&to).exists() {
            return Err(invalid(format!("scene '{to}' already exists")));
        }
        fs::rename(self.scene_path(from), self.scene_path(&to))?;
        if self.manifest.start_scene.as_deref() == Some(from) {
            self.manifest.start_scene = Some(to.clone());
            self.save_manifest()?;
        }
        Ok(to)
    }

    pub fn delete_scene(&mut self, name: &str) -> Result<(), ProjectError> {
        fs::remove_file(self.scene_path(validate_name(name)?))?;
        if self.manifest.start_scene.as_deref() == Some(name) {
            self.manifest.start_scene = self.scenes()?.into_iter().next();
            self.save_manifest()?;
        }
        Ok(())
    }

    pub fn assets(&self) -> Result<Vec<String>, ProjectError> {
        let mut names = list_files(&self.root.join(ASSETS_DIR), is_image_ext)?;
        names.sort_by_key(|n| n.to_lowercase());
        Ok(names)
    }

    pub fn asset_path(&self, name: &str) -> PathBuf {
        self.root.join(ASSETS_DIR).join(name)
    }

    pub fn import_asset(&self, source: &Path) -> Result<String, ProjectError> {
        copy_image(&self.root.join(ASSETS_DIR), source)
    }

    pub fn load_startup(&self) -> Result<Startup, ProjectError> {
        read_json_or_default(&self.root.join(STARTUP_FILE))
    }

    pub fn save_startup(&self, startup: &Startup) -> Result<(), ProjectError> {
        write_json(&self.root.join(STARTUP_FILE), startup)
    }

    pub fn load_motions(&self) -> Result<MotionLibrary, ProjectError> {
        read_json_or_default(&self.root.join(MOTIONS_FILE))
    }

    pub fn save_motions(&self, library: &MotionLibrary) -> Result<(), ProjectError> {
        write_json(&self.root.join(MOTIONS_FILE), library)
    }

    pub fn delete_asset(&self, name: &str) -> Result<(), ProjectError> {
        if name.contains(['/', '\\']) || name.starts_with('.') {
            return Err(invalid("invalid asset name"));
        }
        fs::remove_file(self.asset_path(name))?;
        Ok(())
    }
}

pub(crate) fn copy_image(dir: &Path, source: &Path) -> Result<String, ProjectError> {
    fs::create_dir_all(dir)?;
    let ext = extension(source)
        .filter(|ext| is_image_ext(ext))
        .ok_or_else(|| invalid("only PNG and JPEG images are supported"))?;
    let stem = source
        .file_stem()
        .and_then(|s| s.to_str())
        .map(sanitize)
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "asset".into());
    let mut name = format!("{stem}.{ext}");
    let mut n = 2;
    while dir.join(&name).exists() {
        name = format!("{stem}-{n}.{ext}");
        n += 1;
    }
    fs::copy(source, dir.join(&name))?;
    Ok(name)
}

pub(crate) fn read_json_or_default<T: DeserializeOwned + Default>(
    path: &Path,
) -> Result<T, ProjectError> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(serde_json::from_str(&text)?),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(T::default()),
        Err(e) => Err(e.into()),
    }
}

pub(crate) fn write_json<T: Serialize>(path: &Path, value: &T) -> Result<(), ProjectError> {
    let text = serde_json::to_string_pretty(value)?;
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, text + "\n")?;
    fs::rename(&tmp, path)?;
    Ok(())
}

pub(crate) fn list_files(
    dir: &Path,
    keep: impl Fn(&str) -> bool,
) -> Result<Vec<String>, ProjectError> {
    let mut names = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        if !entry.file_type()?.is_file() {
            continue;
        }
        let path = entry.path();
        if let (Some(name), Some(ext)) =
            (path.file_name().and_then(|n| n.to_str()), extension(&path))
            && keep(&ext)
            && !name.starts_with('.')
        {
            names.push(name.to_string());
        }
    }
    Ok(names)
}

fn extension(path: &Path) -> Option<String> {
    path.extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase)
}

pub(crate) fn is_image_ext(ext: &str) -> bool {
    IMAGE_EXTS.contains(&ext)
}

fn sanitize(stem: &str) -> String {
    stem.chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TempDir(PathBuf);

    impl TempDir {
        fn new(tag: &str) -> Self {
            let path = std::env::temp_dir().join(format!(
                "strator-test-{tag}-{}-{:?}",
                std::process::id(),
                std::thread::current().id()
            ));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn creates_a_2d_project_with_a_start_scene() {
        let dir = TempDir::new("create");
        let project = Project::create(&dir.0, "Game", ProjectKind::TwoD).unwrap();
        assert_eq!(project.scenes().unwrap(), vec!["Main"]);
        assert_eq!(project.manifest.start_scene.as_deref(), Some("Main"));
        let reopened = Project::open(project.root()).unwrap();
        assert_eq!(reopened.manifest, project.manifest);
    }

    #[test]
    fn creates_a_3d_project_with_a_start_scene() {
        let dir = TempDir::new("create3d");
        let project = Project::create(&dir.0, "World", ProjectKind::ThreeD).unwrap();
        assert_eq!(project.scenes().unwrap(), vec!["Main"]);
        let scene: Scene3d = project.load_scene("Main").unwrap();
        assert!(scene.player().is_some());
    }

    #[test]
    fn saves_and_loads_characters() {
        let dir = TempDir::new("characters");
        let project = Project::create(&dir.0, "Game", ProjectKind::TwoD).unwrap();
        assert!(project.load_characters().unwrap().characters.is_empty());
        let mut library = CharacterLibrary::default();
        library.add("Hero", strator_library::character::CharacterLook::random(3));
        project.save_characters(&library).unwrap();
        assert_eq!(project.load_characters().unwrap(), library);
    }

    #[test]
    fn refuses_a_non_empty_folder() {
        let dir = TempDir::new("nonempty");
        fs::create_dir_all(dir.0.join("Game")).unwrap();
        fs::write(dir.0.join("Game/file.txt"), "x").unwrap();
        assert!(Project::create(&dir.0, "Game", ProjectKind::TwoD).is_err());
    }

    #[test]
    fn manages_scenes() {
        let dir = TempDir::new("scenes");
        let mut project = Project::create(&dir.0, "Game", ProjectKind::TwoD).unwrap();
        project.create_scene("Level 2").unwrap();
        assert!(project.create_scene("Level 2").is_err());
        project.rename_scene("Main", "Level 1").unwrap();
        assert_eq!(project.manifest.start_scene.as_deref(), Some("Level 1"));
        project.delete_scene("Level 1").unwrap();
        assert_eq!(project.scenes().unwrap(), vec!["Level 2"]);
        assert_eq!(project.manifest.start_scene.as_deref(), Some("Level 2"));
    }

    #[test]
    fn imports_assets_with_unique_names() {
        let dir = TempDir::new("assets");
        let project = Project::create(&dir.0, "Game", ProjectKind::TwoD).unwrap();
        let source = dir.0.join("hero sprite.png");
        fs::write(&source, b"png").unwrap();
        assert_eq!(project.import_asset(&source).unwrap(), "hero_sprite.png");
        assert_eq!(project.import_asset(&source).unwrap(), "hero_sprite-2.png");
        assert_eq!(project.assets().unwrap().len(), 2);
        let text = dir.0.join("notes.txt");
        fs::write(&text, b"x").unwrap();
        assert!(project.import_asset(&text).is_err());
    }
}
