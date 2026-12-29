//! Custom painting.

use eframe::egui::{self, Align2, Color32, FontId, Mesh, Painter, Pos2, Rect, Stroke, Vec2};

use crate::chart::{History, SECONDS};
use crate::trail::{opacity, Trail};

const DOT_COLOR: Color32 = Color32::from_rgb(90, 220, 255);

/// Draws every dot as exactly one physical pixel.
pub fn dots(ctx: &egui::Context, painter: &Painter, trail: &Trail, now: f64) -> usize {
    let scale = ctx.pixels_per_point();
    let Some(window) = ctx.input(|i| i.viewport().inner_rect) else {
        return 0;
    };
    // Top-left corner of the window in physical screen pixels.
    let origin_x = (window.min.x * scale).round();
    let origin_y = (window.min.y * scale).round();
    let right = (window.max.x * scale).round();
    let bottom = (window.max.y * scale).round();
    let mut mesh = Mesh::default();
    let mut visible_dots = 0;
    for dot in &trail.dots {
        let x = dot.x as f32;
        let y = dot.y as f32;
        if x < origin_x || x >= right || y < origin_y || y >= bottom {
            continue;
        }
        visible_dots += 1;
        let min = Pos2::new((x - origin_x) / scale, (y - origin_y) / scale);
        let color = DOT_COLOR.gamma_multiply(opacity(now - dot.born));
        mesh.add_colored_rect(Rect::from_min_size(min, Vec2::splat(1.0 / scale)), color);
    }
    if !mesh.vertices.is_empty() {
        painter.add(mesh);
    }
    visible_dots
}

/// Draws the rate history as a line with its Y axis maximum.
pub fn chart(ui: &mut egui::Ui, history: &History, now: f64) {
    let (area, _) = ui.allocate_exact_size(Vec2::new(280.0, 100.0), egui::Sense::hover());
    let painter = ui.painter_at(area);
    painter.rect_filled(area, 6.0, Color32::from_black_alpha(120));
    let top = history.y_max();
    let point = |time: f64, hz: f64| {
        Pos2::new(
            area.right() - ((now - time) / SECONDS) as f32 * area.width(),
            area.bottom() - (hz / top) as f32 * area.height(),
        )
    };
    let mut previous = None;
    for &(time, hz) in &history.points {
        let next = hz.map(|hz| point(time, hz));
        if let (Some(a), Some(b)) = (previous, next) {
            painter.line_segment([a, b], Stroke::new(1.5, DOT_COLOR));
        }
        previous = next;
    }
    painter.text(
        area.left_top() + Vec2::new(6.0, 4.0),
        Align2::LEFT_TOP,
        format!("{top:.0} Hz"),
        FontId::proportional(11.0),
        Color32::GRAY,
    );
}
