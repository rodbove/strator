use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

const LIMIT: usize = 12;

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Recent {
    pub projects: Vec<PathBuf>,
}

pub fn config_dir() -> Option<PathBuf> {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .map(|p| p.join("strator"))
}

pub fn default_location() -> PathBuf {
    std::env::var_os("HOME")
        .map(|h| PathBuf::from(h).join("StratorProjects"))
        .unwrap_or_else(|| PathBuf::from("."))
}

impl Recent {
    pub fn load() -> Self {
        config_dir()
            .and_then(|dir| fs::read_to_string(dir.join("recent.json")).ok())
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        let Some(dir) = config_dir() else { return };
        if fs::create_dir_all(&dir).is_err() {
            return;
        }
        if let Ok(text) = serde_json::to_string_pretty(self) {
            let _ = fs::write(dir.join("recent.json"), text);
        }
    }

    pub fn push(&mut self, path: &Path) {
        let path = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
        self.projects.retain(|p| *p != path);
        self.projects.insert(0, path);
        self.projects.truncate(LIMIT);
        self.save();
    }

    pub fn remove(&mut self, path: &Path) {
        self.projects.retain(|p| p != path);
        self.save();
    }
}
