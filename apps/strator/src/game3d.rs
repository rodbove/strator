use std::collections::{BTreeMap, BTreeSet, VecDeque};

use bevy::prelude::*;
use bevy_egui::egui;
use strator_library::motion::MotionSet;
use strator_physics3d::{Aabb, Grid, find_path};
use strator_project::{
    Carry, Door, DoorUse, Entity3d, EntityKind, GameRules, Goal, Message, Rival, RivalMove, Role,
    Scene3d, SettingsStyle, TILE_STEP,
};

use crate::draw;
use crate::i18n::{t, tf};

const SPIN_SPEED: f32 = 1.6;
const BOB_HEIGHT: f32 = 0.08;
const BOB_SPEED: f32 = 2.4;
const REACH: f32 = 0.15;

#[derive(Component)]
pub struct Pickup3d {
    pub item: String,
    pub amount: u32,
    pub base: Vec3,
    pub size: Vec3,
}

#[derive(Debug, Clone, Default)]
pub struct Inventory {
    counts: BTreeMap<String, u32>,
}

impl Inventory {
    pub fn new(names: &[String]) -> Self {
        Self {
            counts: names.iter().map(|n| (n.clone(), 0)).collect(),
        }
    }

    pub fn add(&mut self, item: &str, amount: u32) {
        let item = item.trim();
        if item.is_empty() {
            return;
        }
        *self.counts.entry(item.to_string()).or_insert(0) += amount;
    }

    pub fn with(mut self, names: &[String]) -> Self {
        for name in names {
            self.counts.entry(name.clone()).or_insert(0);
        }
        self
    }

    pub fn count(&self, item: &str) -> u32 {
        self.counts.get(item.trim()).copied().unwrap_or(0)
    }

    pub fn iter(&self) -> impl Iterator<Item = (&String, &u32)> {
        self.counts.iter()
    }
}

pub fn spin_pickups(time: &Time, pickups: &mut Query<(&Pickup3d, &mut Transform)>) {
    let now = time.elapsed_secs();
    for (pickup, mut transform) in pickups {
        let phase = pickup.base.x + pickup.base.z;
        transform.translation =
            pickup.base + Vec3::Y * (BOB_HEIGHT * (now * BOB_SPEED + phase).sin() + BOB_HEIGHT);
        transform.rotation = Quat::from_rotation_y(now * SPIN_SPEED + phase);
    }
}

pub fn touches(player: &Aabb, pickup: &Pickup3d) -> bool {
    player.overlaps(&Aabb::new(pickup.base, pickup.size + Vec3::splat(REACH)))
}

pub type Cell = (i32, i32);

const ARRIVE: f32 = 0.08;
const REPATH: f32 = 0.35;
const LOSE_SIGHT: f32 = 1.6;
const SIGHT_HEIGHT: f32 = 2.5;
const TOUCH: f32 = 0.55;
const HIT_REST: f32 = 2.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gait {
    Idle,
    Walk,
    Run,
}

#[derive(Component)]
pub struct Rival3d {
    pub data: Rival,
    pub home: Cell,
    pub center: Vec3,
    pub size: Vec3,
    pub yaw: f32,
    pub route: Vec<Vec2>,
    pub wait: f32,
    pub patrol: usize,
    pub chasing: bool,
    pub repath: f32,
    pub rest: f32,
    pub motions: MotionSet,
    seed: u64,
}

pub fn cell_of(p: Vec3) -> Cell {
    (p.x.floor() as i32, p.z.floor() as i32)
}

fn cell_center(cell: Cell) -> Vec2 {
    Vec2::new(cell.0 as f32 + 0.5, cell.1 as f32 + 0.5)
}

fn route(grid: &Grid, from: Cell, to: Cell) -> Option<Vec<Vec2>> {
    find_path(grid, from, to).map(|cells| cells.into_iter().skip(1).map(cell_center).collect())
}

impl Rival3d {
    pub fn new(data: Rival, center: Vec3, size: Vec3, id: u64, motions: MotionSet) -> Self {
        Self {
            data,
            home: cell_of(center),
            center,
            size,
            yaw: 0.0,
            route: Vec::new(),
            wait: 0.5 + (id % 7) as f32 * 0.2,
            patrol: 0,
            chasing: false,
            repath: 0.0,
            rest: 0.0,
            motions,
            seed: id.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1,
        }
    }

    fn random(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        (self.seed >> 40) as f32 / (1u64 << 24) as f32
    }

    pub fn back_off(&mut self) {
        self.chasing = false;
        self.route.clear();
        self.wait = HIT_REST;
        self.rest = HIT_REST;
    }

    fn sees(&self, player: Vec3) -> bool {
        let flat = Vec2::new(player.x - self.center.x, player.z - self.center.z).length();
        flat <= self.data.sight && (player.y - self.center.y).abs() <= SIGHT_HEIGHT
    }

    pub fn think(&mut self, grid: &Grid, player: Option<Vec3>, dt: f32) {
        let here = cell_of(self.center);
        self.rest = (self.rest - dt).max(0.0);
        if self.data.chase
            && self.rest <= 0.0
            && let Some(player) = player
        {
            let flat = Vec2::new(player.x - self.center.x, player.z - self.center.z).length();
            if !self.chasing && self.sees(player) {
                self.chasing = true;
                self.repath = 0.0;
            } else if self.chasing && flat > self.data.sight * LOSE_SIGHT {
                self.chasing = false;
                self.route.clear();
                self.wait = 0.8;
            }
            if self.chasing {
                self.repath -= dt;
                if self.repath <= 0.0 {
                    self.repath = REPATH;
                    match route(grid, here, cell_of(player)) {
                        Some(mut path) => {
                            path.push(Vec2::new(player.x, player.z));
                            self.route = path;
                        }
                        None => {
                            self.chasing = false;
                            self.route.clear();
                            self.wait = 0.8;
                        }
                    }
                }
                return;
            }
        }
        if !self.route.is_empty() {
            return;
        }
        self.wait -= dt;
        if self.wait > 0.0 {
            return;
        }
        match self.data.moves {
            RivalMove::Stand => {
                if here != self.home {
                    self.route = route(grid, here, self.home).unwrap_or_default();
                }
                self.wait = 1.0;
            }
            RivalMove::Wander => {
                let radius = self.data.wander.max(1) as i32;
                for _ in 0..8 {
                    let dx = (self.random() * (2 * radius + 1) as f32) as i32 - radius;
                    let dz = (self.random() * (2 * radius + 1) as f32) as i32 - radius;
                    let target = (self.home.0 + dx, self.home.1 + dz);
                    if target == here || !grid.walkable(target) {
                        continue;
                    }
                    if let Some(path) = route(grid, here, target) {
                        self.route = path;
                        break;
                    }
                }
                self.wait = 1.0 + self.random() * 1.5;
            }
            RivalMove::Patrol => {
                let mut points: Vec<Cell> = self.data.path.iter().map(|[x, z]| (*x, *z)).collect();
                if points.len() == 1 {
                    points.insert(0, self.home);
                }
                if !points.is_empty() {
                    let target = points[self.patrol % points.len()];
                    self.patrol = (self.patrol + 1) % points.len();
                    if target != here {
                        self.route = route(grid, here, target).unwrap_or_default();
                    }
                }
                self.wait = 0.5;
            }
        }
    }

    pub fn advance(&mut self, grid: &Grid, dt: f32) -> Gait {
        let speed = if self.chasing {
            self.data.chase_speed
        } else {
            self.data.speed
        };
        let mut budget = speed.max(0.0) * dt;
        let mut moved = Vec2::ZERO;
        while budget > 0.0 {
            let Some(next) = self.route.first().copied() else {
                break;
            };
            let here = Vec2::new(self.center.x, self.center.z);
            let delta = next - here;
            let distance = delta.length();
            if distance <= ARRIVE.max(budget) {
                self.center.x = next.x;
                self.center.z = next.y;
                moved += delta;
                budget -= distance;
                self.route.remove(0);
            } else {
                let step = delta / distance * budget;
                self.center.x += step.x;
                self.center.z += step.y;
                moved += step;
                budget = 0.0;
            }
        }
        let ground = grid
            .height(cell_of(self.center))
            .map_or(self.center.y - self.size.y * 0.5, |h| h as f32 * TILE_STEP);
        self.center.y = ground + self.size.y * 0.5;
        if moved.length_squared() > 1e-6 {
            let target = moved.x.atan2(moved.y);
            let mut delta = (target - self.yaw).rem_euclid(std::f32::consts::TAU);
            if delta > std::f32::consts::PI {
                delta -= std::f32::consts::TAU;
            }
            self.yaw += delta * (1.0 - (-14.0 * dt).exp());
            if self.chasing { Gait::Run } else { Gait::Walk }
        } else {
            Gait::Idle
        }
    }

    pub fn touches(&self, player: &Aabb) -> bool {
        let flat = Vec2::new(
            player.center.x - self.center.x,
            player.center.z - self.center.z,
        )
        .length();
        let vertical = (player.center.y - self.center.y).abs();
        flat < TOUCH && vertical < (player.half.y + self.size.y * 0.5) * 0.9
    }
}

pub const HURT_TIME: f32 = 1.5;
pub const END_DELAY: f32 = 1.2;
const REACH_MARGIN: f32 = 0.3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Win,
    Lose,
}

#[derive(Debug, Clone)]
pub struct Target {
    pub name: String,
    pub area: Aabb,
}

impl Target {
    pub fn reached_by(&self, player: &Aabb) -> bool {
        let grown = Aabb {
            center: self.area.center,
            half: self.area.half + Vec3::splat(REACH_MARGIN),
        };
        grown.overlaps(player)
    }
}

#[derive(Debug, Clone, Default)]
pub struct Progress {
    pub health: u32,
    pub max_health: u32,
    pub elapsed: f32,
    pub reached: BTreeSet<u64>,
    pub hurt: f32,
    pub outcome: Option<Outcome>,
    pub ended: f32,
}

impl Progress {
    pub fn new(rules: &GameRules) -> Self {
        Self {
            health: rules.health,
            max_health: rules.health,
            ..Self::default()
        }
    }

    pub fn carried(&self, rules: &GameRules) -> Self {
        let health = if self.max_health == 0 {
            rules.health
        } else {
            self.health.min(rules.health)
        };
        Self {
            health,
            max_health: rules.health,
            elapsed: self.elapsed,
            ..Self::default()
        }
    }

    pub fn has_health(&self) -> bool {
        self.max_health > 0
    }

    pub fn hit(&mut self, damage: u32) -> bool {
        if self.hurt > 0.0 || self.outcome.is_some() {
            return false;
        }
        self.health = self.health.saturating_sub(damage);
        self.hurt = HURT_TIME;
        true
    }

    pub fn heal(&mut self, amount: u32) {
        self.health = (self.health + amount).min(self.max_health);
    }

    pub fn goal_done(&self, goal: &Goal, inventory: &Inventory) -> bool {
        match goal {
            Goal::Collect { item, count } => inventory.count(item) >= *count,
            Goal::Reach { target } => self.reached.contains(target),
            Goal::Survive { seconds } => self.elapsed >= *seconds,
        }
    }

    pub fn time_left(&self, rules: &GameRules) -> Option<f32> {
        (rules.time_limit > 0.0).then(|| (rules.time_limit - self.elapsed).max(0.0))
    }

    pub fn tick(&mut self, rules: &GameRules, inventory: &Inventory, dt: f32) {
        if self.outcome.is_some() {
            self.ended += dt;
            return;
        }
        self.elapsed += dt;
        self.hurt = (self.hurt - dt).max(0.0);
        let won =
            !rules.goals.is_empty() && rules.goals.iter().all(|g| self.goal_done(g, inventory));
        self.outcome = if self.has_health() && self.health == 0 {
            Some(Outcome::Lose)
        } else if won {
            Some(Outcome::Win)
        } else if self.time_left(rules) == Some(0.0) {
            Some(Outcome::Lose)
        } else {
            None
        };
    }
}

const LETTERS_PER_SECOND: f32 = 40.0;
const READ_TIME: f32 = 2.0;
const READ_PER_LETTER: f32 = 0.05;

#[derive(Component, Debug, Clone)]
pub struct Trigger3d {
    pub id: u64,
    pub message: Message,
    pub once: bool,
    pub area: Aabb,
    pub inside: bool,
    pub fired: bool,
}

impl Trigger3d {
    pub fn enter(&mut self, player: &Aabb) -> Option<Message> {
        let inside = self.area.overlaps(player);
        let entered = inside && !self.inside;
        self.inside = inside;
        if !entered || (self.once && self.fired) || self.message.is_empty() {
            return None;
        }
        self.fired = true;
        Some(self.message.clone())
    }
}

#[derive(Debug, Clone, Default)]
pub struct SceneMemory {
    pub taken: BTreeSet<u64>,
    pub fired: BTreeSet<u64>,
}

#[derive(Resource, Debug, Clone, Default)]
pub struct Journey {
    scenes: BTreeMap<String, SceneMemory>,
}

impl Journey {
    pub fn scene(&self, name: &str) -> Option<&SceneMemory> {
        self.scenes.get(name)
    }

    pub fn scene_mut(&mut self, name: &str) -> &mut SceneMemory {
        self.scenes.entry(name.to_string()).or_default()
    }
}

#[derive(Resource, Debug, Clone)]
pub struct Travel {
    pub arrival: String,
    pub carry: Carry,
    pub player: Option<Entity3d>,
    pub inventory: Inventory,
    pub progress: Progress,
}

pub fn bring_player(scene: &mut Scene3d, mut player: Entity3d) {
    let lift = player.size.y * 0.5 + 0.01;
    player.position = scene
        .player()
        .map(|p| p.position)
        .or_else(|| {
            scene
                .entities
                .iter()
                .find(|e| e.role == Some(Role::Arrival))
                .map(|a| Vec3::new(a.position.x, a.min().y + lift, a.position.z))
        })
        .unwrap_or_else(|| {
            let ground = scene.tile(0, 0).map_or(0.0, |t| t.top());
            Vec3::new(0.5, ground + lift, 0.5)
        });
    scene
        .entities
        .retain(|e| !matches!(e.kind, EntityKind::Player(_)));
    scene.add(player);
}

#[derive(Component, Debug, Clone)]
pub struct Door3d {
    pub name: String,
    pub door: Door,
    pub area: Aabb,
    pub inside: Option<bool>,
}

impl Door3d {
    pub fn update(&mut self, player: &Aabb, pressed: bool) -> bool {
        let inside = self.area.overlaps(player);
        let was = self.inside.replace(inside);
        match self.door.use_by {
            DoorUse::Walk => inside && was == Some(false),
            DoorUse::Key => inside && pressed,
        }
    }

    pub fn shows_hint(&self) -> bool {
        self.door.use_by == DoorUse::Key && self.inside == Some(true)
    }
}

#[derive(Debug, Clone, Default)]
pub struct Story {
    queue: VecDeque<Message>,
    pub current: Option<Message>,
    pub time: f32,
}

impl Story {
    pub fn push(&mut self, message: Message) {
        self.queue.push_back(message);
        if self.current.is_none() {
            self.next();
        }
    }

    fn next(&mut self) {
        self.current = self.queue.pop_front();
        self.time = 0.0;
    }

    pub fn paused(&self) -> bool {
        self.current.as_ref().is_some_and(|m| m.pause)
    }

    pub fn letters(&self) -> usize {
        (self.time * LETTERS_PER_SECOND) as usize
    }

    pub fn tick(&mut self, dt: f32, length: usize) {
        let Some(message) = &self.current else {
            return;
        };
        self.time += dt;
        let read = length as f32 / LETTERS_PER_SECOND + READ_TIME + READ_PER_LETTER * length as f32;
        if !message.pause && self.time >= read {
            self.next();
        }
    }

    pub fn press(&mut self, length: usize) {
        if self.current.is_none() {
            return;
        }
        if self.letters() < length {
            self.time = length as f32 / LETTERS_PER_SECOND;
        } else {
            self.next();
        }
    }
}

pub fn message_box(
    ctx: &egui::Context,
    viewport: egui::Rect,
    story: &Story,
    text: &str,
    style: &SettingsStyle,
) -> bool {
    let Some(message) = &story.current else {
        return false;
    };
    let shown: String = text.chars().take(story.letters()).collect();
    let width = (viewport.width() - 48.0).min(720.0);
    let rect = egui::Rect::from_min_size(
        egui::pos2(
            viewport.center().x - width * 0.5,
            viewport.bottom() - 24.0 - 150.0,
        ),
        egui::vec2(width, 150.0),
    );
    let layer = egui::LayerId::new(egui::Order::Middle, egui::Id::new("story_box"));
    let painter = ctx.layer_painter(layer).with_clip_rect(viewport);
    let text_color = draw::rgb(style.text);
    painter.rect_filled(rect, 10.0, draw::rgba(style.panel, 0.92));
    painter.rect_stroke(
        rect,
        10.0,
        egui::Stroke::new(2.0, draw::rgb(style.accent)),
        egui::StrokeKind::Inside,
    );
    let mut top = rect.top() + 16.0;
    if !message.speaker.trim().is_empty() {
        painter.text(
            egui::pos2(rect.left() + 20.0, top),
            egui::Align2::LEFT_TOP,
            message.speaker.trim(),
            egui::FontId::proportional(18.0),
            draw::rgb(style.accent),
        );
        top += 28.0;
    }
    let galley = painter.layout(
        shown,
        egui::FontId::proportional(18.0),
        text_color,
        rect.width() - 40.0,
    );
    painter.galley(egui::pos2(rect.left() + 20.0, top), galley, text_color);
    if message.pause && story.letters() >= text.chars().count() {
        painter.text(
            rect.right_bottom() - egui::vec2(16.0, 12.0),
            egui::Align2::RIGHT_BOTTOM,
            t("story_continue"),
            egui::FontId::proportional(13.0),
            text_color.gamma_multiply(0.6),
        );
    }
    message.pause
        && ctx.input(|i| i.pointer.primary_clicked())
        && ctx
            .pointer_interact_pos()
            .is_some_and(|p| viewport.contains(p))
}

pub fn door_hint(ctx: &egui::Context, viewport: egui::Rect, text: &str, style: &SettingsStyle) {
    let layer = egui::LayerId::new(egui::Order::Middle, egui::Id::new("door_hint"));
    let painter = ctx.layer_painter(layer).with_clip_rect(viewport);
    let galley = painter.layout_no_wrap(
        text.to_string(),
        egui::FontId::proportional(18.0),
        draw::rgb(style.text),
    );
    let rect = egui::Rect::from_center_size(
        egui::pos2(viewport.center().x, viewport.bottom() - 60.0),
        galley.size() + egui::vec2(32.0, 16.0),
    );
    painter.rect_filled(rect, 8.0, draw::rgba(style.panel, 0.9));
    painter.rect_stroke(
        rect,
        8.0,
        egui::Stroke::new(1.5, draw::rgb(style.accent)),
        egui::StrokeKind::Inside,
    );
    painter.galley(
        rect.center() - galley.size() * 0.5,
        galley,
        draw::rgb(style.text),
    );
}

pub fn clock(seconds: f32) -> String {
    let total = seconds.ceil().max(0.0) as u32;
    format!("{}:{:02}", total / 60, total % 60)
}

pub struct Hud<'a> {
    pub inventory: &'a Inventory,
    pub style: &'a SettingsStyle,
    pub rules: &'a GameRules,
    pub progress: &'a Progress,
    pub targets: &'a BTreeMap<u64, Target>,
}

enum Line {
    Title(String),
    Hearts,
    Pair(String, String),
    Goal(String, bool),
}

fn goal_text(goal: &Goal, hud: &Hud) -> String {
    match goal {
        Goal::Collect { item, count } => tf(
            "goal_collect",
            &[
                ("item", item),
                ("have", &hud.inventory.count(item).min(*count)),
                ("count", count),
            ],
        ),
        Goal::Reach { target } => {
            let name = hud.targets.get(target).map_or("?", |t| t.name.as_str());
            tf("goal_reach", &[("name", &name)])
        }
        Goal::Survive { seconds } => {
            let shown = hud.progress.elapsed.min(*seconds);
            tf(
                "goal_survive",
                &[("time", &clock(shown)), ("total", &clock(*seconds))],
            )
        }
    }
}

pub fn heart(painter: &egui::Painter, center: egui::Pos2, size: f32, color: egui::Color32) {
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(center + egui::vec2(0.0, size * 0.1), color);
    let steps = 32;
    for i in 0..steps {
        let a = std::f32::consts::TAU * i as f32 / steps as f32;
        let x = 16.0 * a.sin().powi(3);
        let y = 13.0 * a.cos() - 5.0 * (2.0 * a).cos() - 2.0 * (3.0 * a).cos() - (4.0 * a).cos();
        mesh.colored_vertex(center + egui::vec2(x, -y) * (size / 34.0), color);
    }
    for i in 0..steps as u32 {
        mesh.add_triangle(0, 1 + i, 1 + (i + 1) % steps as u32);
    }
    painter.add(egui::Shape::mesh(mesh));
}

pub fn paint_hud(ctx: &egui::Context, viewport: egui::Rect, hud: &Hud) {
    let mut lines = Vec::new();
    if hud.progress.has_health() {
        lines.push(Line::Hearts);
    }
    if let Some(left) = hud.progress.time_left(hud.rules) {
        lines.push(Line::Pair(t("hud_time"), clock(left)));
    }
    if !hud.rules.goals.is_empty() {
        lines.push(Line::Title(t("hud_goals")));
        for goal in &hud.rules.goals {
            let done = hud.progress.goal_done(goal, hud.inventory);
            lines.push(Line::Goal(goal_text(goal, hud), done));
        }
    }
    if hud.inventory.iter().next().is_some() {
        lines.push(Line::Title(t("hud_items")));
        for (item, count) in hud.inventory.iter() {
            lines.push(Line::Pair(item.clone(), count.to_string()));
        }
    }
    if lines.is_empty() {
        return;
    }
    let style = hud.style;
    let text = draw::rgb(style.text);
    let accent = draw::rgb(style.accent);
    let layer = egui::LayerId::new(egui::Order::Middle, egui::Id::new("game_hud"));
    let painter = ctx.layer_painter(layer).with_clip_rect(viewport);
    let font = egui::FontId::proportional(16.0);
    let small = egui::FontId::proportional(12.0);
    let pad = 10.0;
    let row = 22.0;
    let heart_size = 18.0;
    let measure = |line: &Line| -> f32 {
        let width = |s: &str, f: &egui::FontId| {
            painter
                .layout_no_wrap(s.to_string(), f.clone(), text)
                .size()
                .x
        };
        match line {
            Line::Title(title) => width(title, &small),
            Line::Hearts => hud.progress.max_health as f32 * (heart_size + 4.0),
            Line::Pair(a, b) => width(a, &font) + width(b, &font) + 24.0,
            Line::Goal(goal, _) => width(goal, &font) + 22.0,
        }
    };
    let width = lines.iter().map(measure).fold(140.0, f32::max) + pad * 2.0;
    let height: f32 = lines
        .iter()
        .map(|l| {
            if matches!(l, Line::Title(_)) {
                20.0
            } else {
                row
            }
        })
        .sum::<f32>()
        + pad * 2.0;
    let rect = egui::Rect::from_min_size(
        viewport.min + egui::vec2(12.0, 12.0),
        egui::vec2(width, height),
    );
    painter.rect_filled(rect, 8.0, draw::rgba(style.panel, 0.85));
    let left = rect.left() + pad;
    let right = rect.right() - pad;
    let mut y = rect.top() + pad;
    for line in &lines {
        match line {
            Line::Title(title) => {
                painter.text(
                    egui::pos2(left, y + 4.0),
                    egui::Align2::LEFT_TOP,
                    title,
                    small.clone(),
                    text.gamma_multiply(0.7),
                );
                y += 20.0;
                continue;
            }
            Line::Hearts => {
                let hurt = hud.progress.hurt > 0.0;
                for i in 0..hud.progress.max_health {
                    let center = egui::pos2(
                        left + heart_size * 0.5 + i as f32 * (heart_size + 4.0),
                        y + row * 0.5,
                    );
                    let full = i < hud.progress.health;
                    let color = if full {
                        egui::Color32::from_rgb(230, 70, 80)
                    } else {
                        text.gamma_multiply(0.25)
                    };
                    let size = if hurt && i == hud.progress.health {
                        heart_size * 1.2
                    } else {
                        heart_size
                    };
                    heart(&painter, center, size, color);
                }
            }
            Line::Pair(a, b) => {
                painter.text(
                    egui::pos2(left, y + row * 0.5),
                    egui::Align2::LEFT_CENTER,
                    a,
                    font.clone(),
                    text,
                );
                painter.text(
                    egui::pos2(right, y + row * 0.5),
                    egui::Align2::RIGHT_CENTER,
                    b,
                    font.clone(),
                    text,
                );
            }
            Line::Goal(goal, done) => {
                let mark = egui::Rect::from_center_size(
                    egui::pos2(left + 6.0, y + row * 0.5),
                    egui::vec2(12.0, 12.0),
                );
                if *done {
                    painter.rect_filled(mark, 3.0, accent);
                } else {
                    painter.rect_stroke(
                        mark,
                        3.0,
                        egui::Stroke::new(1.5, text.gamma_multiply(0.6)),
                        egui::StrokeKind::Inside,
                    );
                }
                let color = if *done {
                    text.gamma_multiply(0.6)
                } else {
                    text
                };
                painter.text(
                    egui::pos2(left + 20.0, y + row * 0.5),
                    egui::Align2::LEFT_CENTER,
                    goal,
                    font.clone(),
                    color,
                );
            }
        }
        y += row;
    }
}

pub fn end_panel(
    ctx: &egui::Context,
    viewport: egui::Rect,
    outcome: Outcome,
    style: &SettingsStyle,
) -> Option<bool> {
    let mut choice = None;
    let layer = egui::LayerId::new(egui::Order::Foreground, egui::Id::new("game_end"));
    let painter = ctx.layer_painter(layer).with_clip_rect(viewport);
    painter.rect_filled(viewport, 0.0, egui::Color32::from_black_alpha(140));
    egui::Area::new(egui::Id::new("game_end_panel"))
        .order(egui::Order::Foreground)
        .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(draw::rgb(style.panel))
                .corner_radius(12.0)
                .inner_margin(24.0)
                .show(ui, |ui| {
                    ui.vertical_centered(|ui| {
                        let title = match outcome {
                            Outcome::Win => t("you_win"),
                            Outcome::Lose => t("you_lose"),
                        };
                        ui.label(
                            egui::RichText::new(title)
                                .size(32.0)
                                .color(draw::rgb(style.text)),
                        );
                        ui.add_space(12.0);
                        ui.horizontal(|ui| {
                            if ui.button(t("play_again")).clicked() {
                                choice = Some(true);
                            }
                            if ui.button(t("game_stop_test")).clicked() {
                                choice = Some(false);
                            }
                        });
                    });
                });
        });
    choice
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_items() {
        let mut inventory = Inventory::new(&["Rope".to_string()]);
        inventory.add("Rope", 2);
        inventory.add(" Food ", 1);
        inventory.add("", 5);
        let counts: Vec<_> = inventory.iter().map(|(k, v)| (k.as_str(), *v)).collect();
        assert_eq!(counts, [("Food", 1), ("Rope", 2)]);
    }

    fn flat_grid(size: i32) -> Grid {
        let mut grid = Grid::new(1);
        for x in 0..size {
            for z in 0..size {
                grid.set((x, z), 0);
            }
        }
        grid
    }

    fn rival(moves: RivalMove) -> Rival3d {
        let data = Rival {
            moves,
            chase: true,
            sight: 3.0,
            ..Rival::default()
        };
        Rival3d::new(
            data,
            Vec3::new(0.5, 0.9, 0.5),
            Vec3::new(0.5, 1.8, 0.5),
            3,
            MotionSet::default(),
        )
    }

    #[test]
    fn chases_a_player_in_sight_and_gives_up_far_away() {
        let grid = flat_grid(12);
        let mut r = rival(RivalMove::Stand);
        r.think(&grid, Some(Vec3::new(2.5, 0.9, 0.5)), 0.1);
        assert!(r.chasing);
        assert!(!r.route.is_empty());
        let before = r.center;
        assert_eq!(r.advance(&grid, 0.2), Gait::Run);
        assert!(r.center.x > before.x);
        r.think(&grid, Some(Vec3::new(11.5, 0.9, 11.5)), 0.1);
        assert!(!r.chasing);
    }

    #[test]
    fn rests_after_a_hit() {
        let grid = flat_grid(12);
        let mut r = rival(RivalMove::Stand);
        r.back_off();
        r.think(&grid, Some(Vec3::new(1.5, 0.9, 0.5)), 0.1);
        assert!(!r.chasing);
        r.think(&grid, Some(Vec3::new(1.5, 0.9, 0.5)), HIT_REST);
        assert!(r.chasing);
    }

    #[test]
    fn wanders_near_home() {
        let grid = flat_grid(20);
        let mut r = rival(RivalMove::Wander);
        r.data.chase = false;
        r.data.wander = 2;
        for _ in 0..400 {
            r.think(&grid, None, 0.05);
            r.advance(&grid, 0.05);
            let cell = cell_of(r.center);
            assert!((cell.0 - r.home.0).abs() <= 2 && (cell.1 - r.home.1).abs() <= 2);
        }
        assert_ne!(r.center, Vec3::new(0.5, 0.9, 0.5));
    }

    #[test]
    fn patrols_the_points_in_order() {
        let grid = flat_grid(10);
        let mut r = rival(RivalMove::Patrol);
        r.data.chase = false;
        r.data.path = vec![[0, 0], [4, 0]];
        let mut reached = false;
        for _ in 0..200 {
            r.think(&grid, None, 0.05);
            r.advance(&grid, 0.05);
            reached |= cell_of(r.center) == (4, 0);
        }
        assert!(reached);
    }

    #[test]
    fn touches_a_close_player() {
        let r = rival(RivalMove::Stand);
        let near = Aabb::new(Vec3::new(0.9, 0.9, 0.5), Vec3::new(0.5, 1.8, 0.5));
        let above = Aabb::new(Vec3::new(0.5, 3.5, 0.5), Vec3::new(0.5, 1.8, 0.5));
        assert!(r.touches(&near));
        assert!(!r.touches(&above));
    }

    fn rules(goals: Vec<Goal>) -> GameRules {
        GameRules {
            health: 3,
            time_limit: 0.0,
            goals,
        }
    }

    fn said(text: &str, pause: bool) -> Message {
        Message {
            text: text.into(),
            pause,
            ..Message::default()
        }
    }

    #[test]
    fn shows_messages_in_order() {
        let mut story = Story::default();
        story.push(said("First", true));
        story.push(said("Second", false));
        assert!(story.paused());
        story.tick(0.05, 5);
        story.press(5);
        assert_eq!(story.letters(), 5);
        story.press(5);
        assert_eq!(
            story.current.as_ref().map(|m| m.text.as_str()),
            Some("Second")
        );
        assert!(!story.paused());
        story.tick(10.0, 6);
        assert!(story.current.is_none());
    }

    fn door(use_by: DoorUse) -> Door3d {
        Door3d {
            name: "Door".into(),
            door: Door {
                scene: "House".into(),
                use_by,
                ..Door::default()
            },
            area: Aabb::new(Vec3::ZERO, Vec3::ONE),
            inside: None,
        }
    }

    #[test]
    fn walk_door_opens_on_enter_only() {
        let inside = Aabb::new(Vec3::ZERO, Vec3::splat(0.5));
        let outside = Aabb::new(Vec3::new(5.0, 0.0, 0.0), Vec3::splat(0.5));
        let mut arrived = door(DoorUse::Walk);
        assert!(!arrived.update(&inside, false));
        let mut walk = door(DoorUse::Walk);
        assert!(!walk.update(&outside, false));
        assert!(walk.update(&inside, false));
        assert!(!walk.update(&inside, false));
    }

    #[test]
    fn key_door_opens_on_a_press_inside() {
        let inside = Aabb::new(Vec3::ZERO, Vec3::splat(0.5));
        let outside = Aabb::new(Vec3::new(5.0, 0.0, 0.0), Vec3::splat(0.5));
        let mut key = door(DoorUse::Key);
        assert!(!key.update(&outside, true));
        assert!(!key.update(&inside, false));
        assert!(key.shows_hint());
        assert!(key.update(&inside, true));
    }

    #[test]
    fn brings_the_player_into_a_scene() {
        let mut room = Scene3d::default();
        room.set_tile(0, 0, 2, strator_project::TileMaterial::Wood);
        let mut player = Entity3d::player(Vec3::new(9.0, 0.9, 9.0));
        player.name = "Mara".into();
        bring_player(&mut room, player.clone());
        let arrived = room.player().unwrap();
        assert_eq!(arrived.name, "Mara");
        assert_eq!(arrived.position.x, 0.5);
        assert!(arrived.min().y > 0.99);
        room.add(Entity3d::arrival(Vec3::new(3.5, 0.1, 3.5), "Hall"));
        bring_player(&mut room, player.clone());
        assert_eq!(room.player().unwrap().position.x, 0.5);
        let mut empty = Scene3d::default();
        empty.add(Entity3d::arrival(Vec3::new(3.5, 0.1, 3.5), "Hall"));
        bring_player(&mut empty, player);
        assert_eq!(empty.player().unwrap().position.x, 3.5);
        assert_eq!(empty.entities.len(), 2);
    }

    #[test]
    fn carries_health_and_time() {
        let mut progress = Progress::new(&rules(Vec::new()));
        progress.hit(2);
        progress.elapsed = 30.0;
        progress.outcome = Some(Outcome::Lose);
        let next = progress.carried(&rules(Vec::new()));
        assert_eq!((next.health, next.max_health, next.elapsed), (1, 3, 30.0));
        assert_eq!(next.outcome, None);
        let fresh = Progress::default().carried(&rules(Vec::new()));
        assert_eq!(fresh.health, 3);
        let mut inventory = Inventory::default();
        inventory.add("Key", 1);
        let inventory = inventory.with(&["Rope".to_string()]);
        assert_eq!((inventory.count("Key"), inventory.count("Rope")), (1, 0));
    }

    #[test]
    fn fires_a_trigger_on_enter() {
        let mut trigger = Trigger3d {
            id: 1,
            message: said("Hello", true),
            once: true,
            area: Aabb::new(Vec3::ZERO, Vec3::ONE),
            inside: false,
            fired: false,
        };
        let inside = Aabb::new(Vec3::ZERO, Vec3::splat(0.5));
        let outside = Aabb::new(Vec3::new(5.0, 0.0, 0.0), Vec3::splat(0.5));
        assert!(trigger.enter(&inside).is_some());
        assert!(trigger.enter(&inside).is_none());
        trigger.enter(&outside);
        assert!(trigger.enter(&inside).is_none());
        trigger.once = false;
        trigger.enter(&outside);
        assert!(trigger.enter(&inside).is_some());
    }

    #[test]
    fn loses_all_health() {
        let rules = rules(vec![Goal::Survive { seconds: 100.0 }]);
        let mut progress = Progress::new(&rules);
        let inventory = Inventory::default();
        assert!(progress.hit(2));
        assert!(!progress.hit(2));
        progress.tick(&rules, &inventory, HURT_TIME);
        progress.heal(5);
        assert_eq!(progress.health, 3);
        assert!(progress.hit(3));
        progress.tick(&rules, &inventory, 0.1);
        assert_eq!(progress.outcome, Some(Outcome::Lose));
    }

    #[test]
    fn wins_when_all_goals_are_done() {
        let rules = rules(vec![
            Goal::Collect {
                item: "Rope".into(),
                count: 2,
            },
            Goal::Reach { target: 7 },
        ]);
        let mut progress = Progress::new(&rules);
        let mut inventory = Inventory::default();
        inventory.add("Rope", 2);
        progress.tick(&rules, &inventory, 0.1);
        assert_eq!(progress.outcome, None);
        progress.reached.insert(7);
        progress.tick(&rules, &inventory, 0.1);
        assert_eq!(progress.outcome, Some(Outcome::Win));
        progress.tick(&rules, &inventory, 0.5);
        assert_eq!(progress.ended, 0.5);
    }

    #[test]
    fn loses_when_time_runs_out() {
        let mut rules = rules(vec![Goal::Reach { target: 1 }]);
        rules.time_limit = 2.0;
        let mut progress = Progress::new(&rules);
        let inventory = Inventory::default();
        progress.tick(&rules, &inventory, 1.5);
        assert_eq!(progress.time_left(&rules), Some(0.5));
        progress.tick(&rules, &inventory, 1.0);
        assert_eq!(progress.outcome, Some(Outcome::Lose));
        assert_eq!(clock(83.2), "1:24");
    }

    #[test]
    fn surviving_wins_and_no_goals_never_win() {
        let survive = rules(vec![Goal::Survive { seconds: 1.0 }]);
        let mut progress = Progress::new(&survive);
        progress.tick(&survive, &Inventory::default(), 1.0);
        assert_eq!(progress.outcome, Some(Outcome::Win));
        let empty = GameRules::default();
        let mut free = Progress::new(&empty);
        free.tick(&empty, &Inventory::default(), 999.0);
        assert_eq!(free.outcome, None);
        assert!(!free.has_health());
    }

    #[test]
    fn touches_a_near_pickup() {
        let pickup = Pickup3d {
            item: "Rope".into(),
            amount: 1,
            base: Vec3::new(0.0, 0.2, 0.0),
            size: Vec3::splat(0.4),
        };
        let near = Aabb::new(Vec3::new(0.5, 0.9, 0.0), Vec3::new(0.5, 1.8, 0.5));
        let far = Aabb::new(Vec3::new(3.0, 0.9, 0.0), Vec3::new(0.5, 1.8, 0.5));
        assert!(touches(&near, &pickup));
        assert!(!touches(&far, &pickup));
    }
}
