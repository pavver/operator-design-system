//! Raised layers of `docs/foundations/elevation.md`: one even shadow with the falloff curve on
//! the sides and around the corners, and an `accent` outline inside the bounds.

use std::f32::consts::FRAC_PI_2;

use egui::epaint::{Mesh, Vertex, WHITE_UV};
use egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, vec2};

use super::palette::{Palette, tint};
use super::units::{BORDER, du};

/// Share of the edge strength at a share of the shadow width.
pub const FALLOFF: [(f32, f32); 6] = [
    (0.0, 1.0),
    (0.1, 0.75),
    (0.25, 0.45),
    (0.45, 0.2),
    (0.7, 0.06),
    (1.0, 0.0),
];

/// Strength of the shadow color at the layer edge.
pub const EDGE_STRENGTH: f32 = 0.45;

/// Points per corner arc of one shadow ring.
const ARC_STEPS: usize = 8;

/// The outline of `rect` grown by `grow`, with corners rounded by `grow`, clockwise from the top.
fn ring(rect: Rect, grow: f32) -> Vec<Pos2> {
    let centers = [
        rect.right_top(),
        rect.right_bottom(),
        rect.left_bottom(),
        rect.left_top(),
    ];
    let mut points = Vec::with_capacity(4 * (ARC_STEPS + 1));
    for (corner, center) in centers.iter().enumerate() {
        for step in 0..=ARC_STEPS {
            let angle = -FRAC_PI_2 + FRAC_PI_2 * (corner as f32 + step as f32 / ARC_STEPS as f32);
            points.push(*center + vec2(angle.cos(), angle.sin()) * grow);
        }
    }
    points
}

/// The shadow around `rect`, `width` wide, as a mesh of rings that follow the falloff curve.
pub fn shadow_mesh(rect: Rect, width: f32, color: Color32, strength: f32) -> Mesh {
    let mut mesh = Mesh::default();
    let rings: Vec<(Vec<Pos2>, Color32)> = FALLOFF
        .iter()
        .map(|&(at, share)| (ring(rect, width * at), tint(color, strength * share)))
        .collect();
    for (points, color) in &rings {
        for point in points {
            mesh.vertices.push(Vertex {
                pos: *point,
                uv: WHITE_UV,
                color: *color,
            });
        }
    }
    let per_ring = 4 * (ARC_STEPS + 1);
    for layer in 0..rings.len() - 1 {
        let inner = (layer * per_ring) as u32;
        let outer = inner + per_ring as u32;
        for i in 0..per_ring as u32 {
            let next = (i + 1) % per_ring as u32;
            mesh.add_triangle(inner + i, outer + i, outer + next);
            mesh.add_triangle(inner + i, outer + next, inner + next);
        }
    }
    mesh
}

/// The raised shadow of a layer occupying `rect`, `blur` DU wide, as a [`Shape`].
pub fn raised_shadow_shape(rect: Rect, blur: f32, palette: &Palette) -> Shape {
    Shape::mesh(shadow_mesh(rect, du(blur), palette.shadow, EDGE_STRENGTH))
}

/// Paints the raised shadow of a layer occupying `rect`, `blur` DU wide (default `raised_shadow`).
pub fn paint_raised_shadow(painter: &Painter, rect: Rect, blur: f32, palette: &Palette) {
    painter.add(raised_shadow_shape(rect, blur, palette));
}

/// Paints the `0.25 DU` `accent` outline of a raised layer.
pub fn paint_raised_outline(painter: &Painter, rect: Rect, palette: &Palette) {
    painter.rect_stroke(
        rect,
        0.0,
        Stroke::new(BORDER, palette.accent),
        StrokeKind::Inside,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::pos2;

    #[test]
    fn the_shadow_fades_from_the_edge_to_nothing() {
        let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(10.0, 10.0));
        let mesh = shadow_mesh(rect, 72.0, Color32::BLACK, EDGE_STRENGTH);
        let first = mesh.vertices.first().map(|v| v.color.a());
        let last = mesh.vertices.last().map(|v| v.color.a());
        assert_eq!(first, Some((255.0 * EDGE_STRENGTH).round() as u8));
        assert_eq!(last, Some(0));
        let far = mesh
            .vertices
            .iter()
            .map(|v| v.pos.x)
            .fold(f32::MIN, f32::max);
        assert!(
            (far - 82.0).abs() < 1e-3,
            "the shadow reaches its full width"
        );
    }
}
