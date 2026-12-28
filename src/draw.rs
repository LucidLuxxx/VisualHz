//! Custom painting.

use eframe::egui::{self, Color32, Mesh, Painter, Pos2, Rect, Vec2};

use crate::trail::{Trail, opacity};

const DOT_COLOR: Color32 = Color32::from_rgb(90, 220, 255);

/// Draws every dot as exactly one physical pixel.
pub fn dots(ctx: &egui::Context, painter: &Painter, trail: &Trail, now: f64) {
    let scale = ctx.pixels_per_point();
    let Some(window) = ctx.input(|i| i.viewport().inner_rect) else {
        return;
    };
    // Top-left corner of the window in physical screen pixels.
    let origin_x = (window.min.x * scale).round();
    let origin_y = (window.min.y * scale).round();
    let mut mesh = Mesh::default();
    for dot in &trail.dots {
        let min = Pos2::new(
            (dot.x as f32 - origin_x) / scale,
            (dot.y as f32 - origin_y) / scale,
        );
        let color = DOT_COLOR.gamma_multiply(opacity(now - dot.born));
        mesh.add_colored_rect(Rect::from_min_size(min, Vec2::splat(1.0 / scale)), color);
    }
    painter.add(mesh);
}