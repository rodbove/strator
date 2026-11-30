use std::f32::consts::FRAC_PI_2;
use std::sync::Arc;

use bevy_egui::egui::{self, Color32, Pos2, Rect, Vec2, emath::Rot2};

const ARC_STEPS: usize = 8;

pub fn rgb(color: [u8; 3]) -> Color32 {
    Color32::from_rgb(color[0], color[1], color[2])
}

pub fn rgba(color: [u8; 3], alpha: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(
        color[0],
        color[1],
        color[2],
        (alpha.clamp(0.0, 1.0) * 255.0).round() as u8,
    )
}

pub fn mix(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    let t = t.clamp(0.0, 1.0);
    std::array::from_fn(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t).round() as u8)
}

#[derive(Debug, Clone, Copy)]
pub struct Turn {
    pub center: Pos2,
    pub rot: Rot2,
}

impl Turn {
    pub fn new(center: Pos2, degrees: f32) -> Self {
        Self {
            center,
            rot: Rot2::from_angle(degrees.to_radians()),
        }
    }

    pub fn angle(&self) -> f32 {
        self.rot.angle()
    }

    pub fn point(&self, p: Pos2) -> Pos2 {
        self.center + self.rot * (p - self.center)
    }

    fn points(&self, points: &mut [Pos2]) {
        for p in points {
            *p = self.point(*p);
        }
    }
}

pub fn rounded(rect: Rect, radius: f32) -> Vec<Pos2> {
    let radius = radius.clamp(0.0, rect.width().min(rect.height()) * 0.5);
    if radius < 0.5 {
        return vec![
            rect.left_top(),
            rect.right_top(),
            rect.right_bottom(),
            rect.left_bottom(),
        ];
    }
    let corners = [
        (rect.right_bottom() - Vec2::splat(radius), 0.0),
        (rect.left_bottom() + egui::vec2(radius, -radius), FRAC_PI_2),
        (rect.left_top() + Vec2::splat(radius), FRAC_PI_2 * 2.0),
        (
            rect.right_top() + egui::vec2(-radius, radius),
            FRAC_PI_2 * 3.0,
        ),
    ];
    let mut points = Vec::with_capacity(4 * (ARC_STEPS + 1));
    for (center, start) in corners {
        for step in 0..=ARC_STEPS {
            let angle = start + FRAC_PI_2 * step as f32 / ARC_STEPS as f32;
            points.push(center + radius * egui::vec2(angle.cos(), angle.sin()));
        }
    }
    points
}

pub fn fill(
    painter: &egui::Painter,
    rect: Rect,
    radius: f32,
    turn: Turn,
    top: Color32,
    bottom: Color32,
) {
    let mut points = rounded(rect, radius);
    let height = rect.height().max(1.0);
    let colors: Vec<Color32> = points
        .iter()
        .map(|p| top.lerp_to_gamma(bottom, (p.y - rect.top()) / height))
        .collect();
    turn.points(&mut points);
    let mut mesh = egui::Mesh::default();
    let middle = turn.point(rect.center());
    mesh.colored_vertex(middle, top.lerp_to_gamma(bottom, 0.5));
    for (p, c) in points.iter().zip(colors) {
        mesh.colored_vertex(*p, c);
    }
    let count = points.len() as u32;
    for i in 0..count {
        mesh.add_triangle(0, 1 + i, 1 + (i + 1) % count);
    }
    painter.add(egui::Shape::mesh(mesh));
}

pub fn stroke(
    painter: &egui::Painter,
    rect: Rect,
    radius: f32,
    turn: Turn,
    width: f32,
    color: Color32,
) {
    let inset = width * 0.5;
    let mut points = rounded(rect.shrink(inset), (radius - inset).max(0.0));
    turn.points(&mut points);
    painter.add(egui::Shape::closed_line(
        points,
        egui::Stroke::new(width, color),
    ));
}

pub fn soft(
    painter: &egui::Painter,
    rect: Rect,
    radius: f32,
    turn: Turn,
    spread: f32,
    color: [u8; 3],
    alpha: f32,
) {
    let layers = ((spread / 2.0).ceil() as usize).clamp(1, 8);
    for layer in (0..layers).rev() {
        let grow = spread * (layer as f32 + 1.0) / layers as f32;
        let c = rgba(color, alpha / layers as f32);
        fill(painter, rect.expand(grow), radius + grow, turn, c, c);
    }
}

pub fn image(
    painter: &egui::Painter,
    texture: egui::TextureId,
    rect: Rect,
    turn: Turn,
    tint: Color32,
) {
    let uv = Rect::from_min_max(Pos2::ZERO, egui::pos2(1.0, 1.0));
    let mut mesh = egui::Mesh::with_texture(texture);
    quad(&mut mesh, rect, uv, turn, tint);
    painter.add(egui::Shape::mesh(mesh));
}

fn quad(mesh: &mut egui::Mesh, rect: Rect, uv: Rect, turn: Turn, tint: Color32) {
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return;
    }
    let base = mesh.vertices.len() as u32;
    for (p, t) in [
        (rect.left_top(), uv.left_top()),
        (rect.right_top(), uv.right_top()),
        (rect.right_bottom(), uv.right_bottom()),
        (rect.left_bottom(), uv.left_bottom()),
    ] {
        mesh.vertices.push(egui::epaint::Vertex {
            pos: turn.point(p),
            uv: t,
            color: tint,
        });
    }
    mesh.add_triangle(base, base + 1, base + 2);
    mesh.add_triangle(base, base + 2, base + 3);
}

pub fn nine_slice(
    painter: &egui::Painter,
    (texture, size): (egui::TextureId, Vec2),
    rect: Rect,
    (corner, slice): (f32, f32),
    turn: Turn,
    tint: Color32,
) {
    let slice = slice.clamp(0.0, size.x.min(size.y) * 0.5);
    let corner = corner.clamp(0.0, rect.width().min(rect.height()) * 0.5);
    if slice <= 0.0 || corner <= 0.0 {
        image(painter, texture, rect, turn, tint);
        return;
    }
    let u = [0.0, slice / size.x, 1.0 - slice / size.x, 1.0];
    let v = [0.0, slice / size.y, 1.0 - slice / size.y, 1.0];
    let x = [
        rect.left(),
        rect.left() + corner,
        rect.right() - corner,
        rect.right(),
    ];
    let y = [
        rect.top(),
        rect.top() + corner,
        rect.bottom() - corner,
        rect.bottom(),
    ];
    let mut mesh = egui::Mesh::with_texture(texture);
    for row in 0..3 {
        for col in 0..3 {
            quad(
                &mut mesh,
                Rect::from_min_max(
                    egui::pos2(x[col], y[row]),
                    egui::pos2(x[col + 1], y[row + 1]),
                ),
                Rect::from_min_max(
                    egui::pos2(u[col], v[row]),
                    egui::pos2(u[col + 1], v[row + 1]),
                ),
                turn,
                tint,
            );
        }
    }
    painter.add(egui::Shape::mesh(mesh));
}

pub fn galley(
    painter: &egui::Painter,
    galley: &Arc<egui::Galley>,
    top_left: Pos2,
    turn: Turn,
    color: Color32,
) {
    painter.add(
        egui::epaint::TextShape::new(turn.point(top_left), galley.clone(), color)
            .with_override_text_color(color)
            .with_angle(turn.angle()),
    );
}

pub fn ring(steps: usize, radius: f32) -> impl Iterator<Item = Vec2> {
    (0..steps).map(move |i| {
        let angle = std::f32::consts::TAU * i as f32 / steps as f32;
        radius * egui::vec2(angle.cos(), angle.sin())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounded_rect_stays_inside() {
        let rect = Rect::from_min_size(Pos2::ZERO, egui::vec2(100.0, 40.0));
        let points = rounded(rect, 30.0);
        assert_eq!(points.len(), 4 * (ARC_STEPS + 1));
        for p in points {
            assert!(rect.expand(0.01).contains(p), "{p:?}");
        }
        assert_eq!(rounded(rect, 0.0).len(), 4);
    }

    #[test]
    fn turns_around_the_center() {
        let turn = Turn::new(egui::pos2(10.0, 10.0), 90.0);
        let p = turn.point(egui::pos2(20.0, 10.0));
        assert!((p - egui::pos2(10.0, 20.0)).length() < 0.001);
    }

    #[test]
    fn mixes_colors() {
        assert_eq!(mix([0, 0, 0], [200, 100, 50], 0.5), [100, 50, 25]);
        assert_eq!(mix([0, 0, 0], [200, 100, 50], 2.0), [200, 100, 50]);
    }
}
