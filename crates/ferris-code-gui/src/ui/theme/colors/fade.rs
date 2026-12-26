use eframe::egui::{Context, lerp};

use crate::ui::theme::colors::palette::{self, Palette};
use crate::ui::theme::restyle;

const SECS: f64 = 0.3;

type Shade = (Palette, f32);

#[derive(Default)]
pub struct Fade {
    to: Option<Shade>,
    under_way: Option<(Shade, f64)>,
}

impl Fade {
    pub fn follow(&mut self, ctx: &Context, wanted: &Palette, light: bool, still: bool) {
        let now = ctx.input(|i| i.time);
        let to = (*wanted, if light { 1.0 } else { 0.0 });
        if self.to != Some(to) {
            let began = if self.to.is_none() { now - SECS } else { now };
            self.under_way = Some(((palette::shown(), palette::lightness()), began));
            self.to = Some(to);
            palette::choose(&to.0);
        }
        let Some((from, began)) = self.under_way else {
            return;
        };
        let t = if still {
            1.0
        } else {
            ((now - began) / SECS).clamp(0.0, 1.0) as f32
        };
        palette::show(&from.0.mixed(&to.0, t), lerp(from.1..=to.1, t));
        restyle(ctx);
        if t < 1.0 {
            ctx.request_repaint();
        } else {
            self.under_way = None;
        }
    }
}
