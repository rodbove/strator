use serde::{Deserialize, Serialize};

pub const STARTUP_FILE: &str = "startup.json";
pub const CANVAS_WIDTH: f32 = 1280.0;
pub const CANVAS_HEIGHT: f32 = 720.0;
pub const MIN_ITEM_SIZE: f32 = 8.0;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(tag = "rule", content = "seconds", rename_all = "snake_case")]
pub enum Skip {
    Any,
    After(f32),
    Never,
}

impl Skip {
    pub fn allowed(self, time: f32) -> bool {
        match self {
            Skip::Any => true,
            Skip::After(seconds) => time >= seconds,
            Skip::Never => false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Align {
    Left,
    #[default]
    Center,
    Right,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "do", content = "scene", rename_all = "snake_case")]
pub enum ButtonAction {
    Start,
    Scene(String),
    Quit,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ItemKind {
    Text {
        text: String,
        size: f32,
        color: [u8; 3],
        #[serde(default)]
        align: Align,
    },
    Image {
        asset: String,
    },
    Button {
        text: String,
        size: f32,
        color: [u8; 3],
        fill: [u8; 3],
        action: ButtonAction,
    },
}

impl ItemKind {
    pub fn text(text: &str, size: f32) -> Self {
        ItemKind::Text {
            text: text.to_string(),
            size,
            color: [240, 240, 240],
            align: Align::Center,
        }
    }

    pub fn button(text: &str, action: ButtonAction) -> Self {
        ItemKind::Button {
            text: text.to_string(),
            size: 32.0,
            color: [250, 250, 250],
            fill: [70, 110, 190],
            action,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Item {
    pub id: u64,
    pub rect: [f32; 4],
    pub kind: ItemKind,
}

impl Item {
    pub fn clamp(&mut self) {
        let [x, y, w, h] = self.rect;
        let w = w.clamp(MIN_ITEM_SIZE, CANVAS_WIDTH);
        let h = h.clamp(MIN_ITEM_SIZE, CANVAS_HEIGHT);
        self.rect = [
            x.clamp(-w + MIN_ITEM_SIZE, CANVAS_WIDTH - MIN_ITEM_SIZE),
            y.clamp(-h + MIN_ITEM_SIZE, CANVAS_HEIGHT - MIN_ITEM_SIZE),
            w,
            h,
        ];
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Screen {
    pub name: String,
    pub background: [u8; 3],
    #[serde(default)]
    pub items: Vec<Item>,
    #[serde(default = "default_duration")]
    pub duration: f32,
    #[serde(default = "default_fade")]
    pub fade: f32,
    #[serde(default = "default_skip")]
    pub skip: Skip,
}

fn default_duration() -> f32 {
    3.0
}

fn default_fade() -> f32 {
    0.5
}

fn default_skip() -> Skip {
    Skip::Any
}

fn centered(width: f32, height: f32, center_y: f32) -> [f32; 4] {
    [
        (CANVAS_WIDTH - width) * 0.5,
        center_y - height * 0.5,
        width,
        height,
    ]
}

impl Screen {
    pub fn splash(name: &str, title: &str) -> Self {
        let mut screen = Self {
            name: name.to_string(),
            background: [18, 20, 26],
            items: Vec::new(),
            duration: default_duration(),
            fade: default_fade(),
            skip: default_skip(),
        };
        screen.add(
            centered(900.0, 120.0, CANVAS_HEIGHT * 0.5),
            ItemKind::text(title, 64.0),
        );
        screen
    }

    pub fn menu(name: &str, title: &str, start: &str, quit: &str) -> Self {
        let mut screen = Self::splash(name, title);
        screen.items[0].rect = centered(900.0, 120.0, 220.0);
        screen.add(
            centered(320.0, 72.0, 420.0),
            ItemKind::button(start, ButtonAction::Start),
        );
        screen.add(
            centered(320.0, 72.0, 520.0),
            ItemKind::button(quit, ButtonAction::Quit),
        );
        screen
    }

    pub fn next_id(&self) -> u64 {
        self.items.iter().map(|i| i.id).max().unwrap_or(0) + 1
    }

    pub fn add(&mut self, rect: [f32; 4], kind: ItemKind) -> u64 {
        let id = self.next_id();
        let mut item = Item { id, rect, kind };
        item.clamp();
        self.items.push(item);
        id
    }

    pub fn get(&self, id: u64) -> Option<&Item> {
        self.items.iter().find(|i| i.id == id)
    }

    pub fn get_mut(&mut self, id: u64) -> Option<&mut Item> {
        self.items.iter_mut().find(|i| i.id == id)
    }

    pub fn remove(&mut self, id: u64) -> Option<Item> {
        let index = self.items.iter().position(|i| i.id == id)?;
        Some(self.items.remove(index))
    }

    pub fn duplicate(&mut self, id: u64) -> Option<u64> {
        let mut copy = self.get(id)?.clone();
        copy.rect[0] += 20.0;
        copy.rect[1] += 20.0;
        let new_id = self.next_id();
        copy.id = new_id;
        copy.clamp();
        self.items.push(copy);
        Some(new_id)
    }

    pub fn reorder(&mut self, id: u64, step: isize) {
        let Some(index) = self.items.iter().position(|i| i.id == id) else {
            return;
        };
        let target = index as isize + step;
        if (0..self.items.len() as isize).contains(&target) {
            self.items.swap(index, target as usize);
        }
    }

    pub fn alpha(&self, time: f32) -> f32 {
        let fade = self.fade.max(0.0);
        if fade <= 0.0 {
            return 1.0;
        }
        let fade_in = (time / fade).clamp(0.0, 1.0);
        let fade_out = ((self.duration - time) / fade).clamp(0.0, 1.0);
        fade_in.min(fade_out)
    }

    pub fn buttons(&self) -> impl Iterator<Item = &Item> {
        self.items
            .iter()
            .filter(|i| matches!(i.kind, ItemKind::Button { .. }))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayTest {
    #[serde(default = "yes")]
    pub splashes: bool,
    #[serde(default = "yes")]
    pub menu: bool,
}

fn yes() -> bool {
    true
}

impl Default for PlayTest {
    fn default() -> Self {
        Self {
            splashes: true,
            menu: true,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Startup {
    #[serde(default)]
    pub splashes: Vec<Screen>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub menu: Option<Screen>,
    #[serde(default)]
    pub play_test: PlayTest,
}

impl Startup {
    pub fn screens_mut(&mut self) -> impl Iterator<Item = &mut Screen> {
        self.splashes.iter_mut().chain(self.menu.iter_mut())
    }

    fn items_mut(&mut self) -> impl Iterator<Item = &mut Item> {
        self.screens_mut().flat_map(|s| s.items.iter_mut())
    }

    pub fn uses_asset(&self, asset: &str) -> bool {
        self.splashes
            .iter()
            .chain(self.menu.iter())
            .flat_map(|s| s.items.iter())
            .any(|i| matches!(&i.kind, ItemKind::Image { asset: a } if a == asset))
    }

    pub fn forget_asset(&mut self, asset: &str) {
        for screen in self.screens_mut() {
            screen
                .items
                .retain(|i| !matches!(&i.kind, ItemKind::Image { asset: a } if a == asset));
        }
    }

    pub fn rename_scene(&mut self, from: &str, to: &str) {
        for item in self.items_mut() {
            if let ItemKind::Button {
                action: ButtonAction::Scene(name),
                ..
            } = &mut item.kind
                && name == from
            {
                *name = to.to_string();
            }
        }
    }

    pub fn forget_scene(&mut self, scene: &str) {
        for item in self.items_mut() {
            if let ItemKind::Button { action, .. } = &mut item.kind
                && *action == ButtonAction::Scene(scene.to_string())
            {
                *action = ButtonAction::Start;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn startup() -> Startup {
        let mut menu = Screen::menu("Menu", "My game", "Play", "Quit");
        menu.add(
            [0.0, 0.0, 100.0, 50.0],
            ItemKind::button("Level 2", ButtonAction::Scene("Level 2".into())),
        );
        menu.add(
            [0.0, 0.0, 200.0, 200.0],
            ItemKind::Image {
                asset: "logo.png".into(),
            },
        );
        Startup {
            splashes: vec![Screen::splash("Logo", "Studio")],
            menu: Some(menu),
            play_test: PlayTest::default(),
        }
    }

    #[test]
    fn items_get_unique_ids() {
        let mut screen = Screen::splash("Logo", "Hi");
        let a = screen.add([0.0; 4], ItemKind::text("a", 20.0));
        let b = screen.duplicate(a).unwrap();
        assert_ne!(a, b);
        assert!(screen.get(b).is_some());
        assert!(screen.remove(a).is_some());
        assert!(screen.get(a).is_none());
    }

    #[test]
    fn items_stay_on_the_canvas() {
        let mut item = Item {
            id: 1,
            rect: [5000.0, -5000.0, 0.0, 99999.0],
            kind: ItemKind::text("a", 20.0),
        };
        item.clamp();
        let [x, y, w, h] = item.rect;
        assert_eq!(w, MIN_ITEM_SIZE);
        assert_eq!(h, CANVAS_HEIGHT);
        assert!(x < CANVAS_WIDTH && y > -h);
    }

    #[test]
    fn reorders_items() {
        let mut screen = Screen::splash("Logo", "Hi");
        let first = screen.items[0].id;
        let second = screen.add([0.0; 4], ItemKind::text("b", 20.0));
        screen.reorder(second, -1);
        assert_eq!(screen.items[0].id, second);
        screen.reorder(second, -1);
        assert_eq!(screen.items[0].id, second);
        assert_eq!(screen.items[1].id, first);
    }

    #[test]
    fn fades_in_and_out() {
        let screen = Screen::splash("Logo", "Hi");
        assert_eq!(screen.alpha(0.0), 0.0);
        assert_eq!(screen.alpha(screen.duration * 0.5), 1.0);
        assert_eq!(screen.alpha(screen.duration), 0.0);
    }

    #[test]
    fn skip_rules() {
        assert!(Skip::Any.allowed(0.0));
        assert!(!Skip::After(1.0).allowed(0.5));
        assert!(Skip::After(1.0).allowed(1.0));
        assert!(!Skip::Never.allowed(100.0));
    }

    #[test]
    fn follows_scene_renames_and_deletes() {
        let mut startup = startup();
        startup.rename_scene("Level 2", "Cave");
        let actions = |s: &Startup| {
            s.menu
                .as_ref()
                .unwrap()
                .buttons()
                .map(|b| match &b.kind {
                    ItemKind::Button { action, .. } => action.clone(),
                    _ => unreachable!(),
                })
                .collect::<Vec<_>>()
        };
        assert!(actions(&startup).contains(&ButtonAction::Scene("Cave".into())));
        startup.forget_scene("Cave");
        assert!(!actions(&startup).contains(&ButtonAction::Scene("Cave".into())));
    }

    #[test]
    fn forgets_deleted_assets() {
        let mut startup = startup();
        assert!(startup.uses_asset("logo.png"));
        startup.forget_asset("logo.png");
        assert!(!startup.uses_asset("logo.png"));
    }

    #[test]
    fn old_files_load_with_defaults() {
        let startup: Startup = serde_json::from_str("{}").unwrap();
        assert!(startup.splashes.is_empty());
        assert!(startup.menu.is_none());
        assert_eq!(startup.play_test, PlayTest::default());
    }

    #[test]
    fn round_trips_through_json() {
        let startup = startup();
        let text = serde_json::to_string(&startup).unwrap();
        let back: Startup = serde_json::from_str(&text).unwrap();
        assert_eq!(back, startup);
    }
}
