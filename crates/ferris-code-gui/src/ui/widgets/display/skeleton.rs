use std::f32::consts::FRAC_PI_2;

use eframe::egui::{Color32, Mesh, Painter, Rect, Shape, pos2};

use crate::ui::theme::color;

const SWEEP_SECS: f32 = 1.7;
const SWEEP_WIDTH: f32 = 150.0;
const SPAN: f32 = 900.0;
const STEP: f32 = 10.0;
const CORNER_STEPS: usize = 4;

pub struct Shimmer {
    glint: Option<f32>,
    alpha: f32,
}

impl Shimmer {
    pub fn new(time: f64, still: bool, alpha: f32) -> Self {
        let turn = (time as f32 / SWEEP_SECS).fract();
        let from = -SWEEP_WIDTH;
        Self {
            glint: (!still).then_some(from + turn * (SPAN + 2.0 * SWEEP_WIDTH)),
            alpha,
        }
    }

    fn tint(&self, x: f32) -> Color32 {
        let near = self.glint.map_or(0.0, |glint| {
            (1.0 - (x - glint).abs() / SWEEP_WIDTH).max(0.0)
        });
        let glow = near * near * (3.0 - 2.0 * near);
        color::selected()
            .lerp_to_gamma(color::input_border(), glow)
            .gamma_multiply(self.alpha)
    }

    pub fn bar(&self, p: &Painter, rect: Rect) {
        let radius = (rect.height() / 2.0).min(5.0);
        let mut mesh = Mesh::default();
        for (x, inset) in columns(rect.width(), radius) {
            let x = rect.left() + x;
            let tint = self.tint(x - p.clip_rect().left());
            mesh.colored_vertex(pos2(x, rect.top() + inset), tint);
            mesh.colored_vertex(pos2(x, rect.bottom() - inset), tint);
        }
        for i in (0..mesh.vertices.len() as u32 - 2).step_by(2) {
            mesh.add_triangle(i, i + 1, i + 2);
            mesh.add_triangle(i + 1, i + 2, i + 3);
        }
        p.add(Shape::mesh(mesh));
    }
}

fn columns(width: f32, radius: f32) -> Vec<(f32, f32)> {
    let corner: Vec<(f32, f32)> = (0..=CORNER_STEPS)
        .map(|i| {
            let a = FRAC_PI_2 * i as f32 / CORNER_STEPS as f32;
            (radius * (1.0 - a.cos()), radius * (1.0 - a.sin()))
        })
        .collect();
    let middle = (width - 2.0 * radius).max(0.0);
    let steps = (middle / STEP).ceil().max(1.0) as usize;
    let inside = (1..steps).map(|i| (radius + middle * i as f32 / steps as f32, 0.0));
    let end = corner.iter().rev().map(|&(x, inset)| (width - x, inset));
    corner.iter().copied().chain(inside).chain(end).collect()
}

#[cfg(test)]
mod tests {
    use super::columns;

    #[test]
    fn a_bar_goes_left_to_right_with_round_ends() {
        for width in [12.0, 40.0, 333.0] {
            let c = columns(width, 5.0);
            assert!(c.windows(2).all(|w| w[0].0 <= w[1].0), "{width}");
            assert_eq!(c[0], (0.0, 5.0));
            assert_eq!(c[c.len() - 1], (width, 5.0));
        }
    }
}
