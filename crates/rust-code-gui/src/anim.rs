//! Animații scurte: panourile se deschid și se închid alunecând, nu apar dintr-o dată.
//!
//! Toate țin cont de "Reduce motion" (atunci se schimbă imediat).

use eframe::egui::{
    Align, Color32, Context, Frame, Id, Layout, Panel, Rect, Ui, UiBuilder, emath::easing, pos2,
    vec2,
};

/// Cât durează deschiderea / închiderea unui panou.
pub const PANEL_SECS: f32 = 0.22;

/// 0 (închis) .. 1 (deschis), repede la început și lin la final, în ambele direcții.
pub fn openness(ctx: &Context, id: Id, open: bool, reduce_motion: bool) -> f32 {
    let secs = if reduce_motion { 0.0 } else { PANEL_SECS };
    ctx.animate_bool_with_time_and_easing(id, open, secs, easing::cubic_out)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Edge {
    Left,
    Right,
}

/// Spațiul din jurul conținutului unui panou (stânga, dreapta, sus, jos).
#[derive(Clone, Copy)]
pub struct Padding(pub f32, pub f32, pub f32, pub f32);

/// Un panou lateral care alunecă: ocupă `width * t` și conținutul (mereu la lățimea întreagă)
/// se mișcă odată cu marginea lui, tăiat la ce se vede.
pub struct Drawer {
    pub id: &'static str,
    pub edge: Edge,
    pub width: f32,
    pub fill: Color32,
    pub padding: Padding,
}

impl Drawer {
    /// Întoarce dreptunghiul panoului, dacă se vede ceva din el.
    pub fn show(self, ui: &mut Ui, t: f32, add: impl FnOnce(&mut Ui)) -> Option<Rect> {
        if t <= 0.001 {
            return None;
        }
        let panel = match self.edge {
            Edge::Left => Panel::left(self.id),
            Edge::Right => Panel::right(self.id),
        };
        let resp = panel
            .exact_size(self.width * t)
            .resizable(false)
            .frame(Frame::new().fill(self.fill))
            .show(ui, |ui| {
                let shown = ui.max_rect();
                let left = match self.edge {
                    Edge::Left => shown.right() - self.width,
                    Edge::Right => shown.left(),
                };
                let Padding(l, r, top, bottom) = self.padding;
                let content = Rect::from_min_max(
                    pos2(left + l, shown.top() + top),
                    pos2(left + self.width - r, shown.bottom() - bottom),
                );
                // copil care nu ocupă loc în panou, ca panoul să rămână la lățimea animată
                let mut child = ui.new_child(
                    UiBuilder::new()
                        .max_rect(content)
                        .layout(Layout::top_down(Align::Min)),
                );
                child.set_clip_rect(shown.intersect(ui.clip_rect()));
                child.multiply_opacity((t * 1.4).min(1.0));
                add(&mut child);
            });
        Some(resp.response.rect)
    }
}

/// Lățimea unui panou în timpul animației (pentru ce trebuie aliniat cu el, ca bara de sus).
pub fn shown_width(width: f32, t: f32) -> f32 {
    if t <= 0.001 { 0.0 } else { width * t }
}

/// Un dreptunghi de lățime `w` lipit de marginea `edge` a lui `outer`.
pub fn strip(outer: Rect, edge: Edge, w: f32) -> Rect {
    match edge {
        Edge::Left => Rect::from_min_size(outer.min, vec2(w, outer.height())),
        Edge::Right => Rect::from_min_size(
            pos2(outer.right() - w, outer.top()),
            vec2(w, outer.height()),
        ),
    }
}
