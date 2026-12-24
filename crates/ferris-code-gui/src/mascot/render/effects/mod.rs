mod particles;
mod shapes;
mod thoughts;

use eframe::egui::{Align2, Color32, FontId, Painter, Pos2};
use glam::Vec3;

use crate::mascot::animation::pose::{Fx, Pose};
use crate::mascot::model::scene::rig::Anchors;
use crate::mascot::motion::math::{frac, sstep};

pub(super) struct Stage<'a, P: Fn(Vec3) -> Pos2> {
    p: &'a Painter,
    anchors: &'a Anchors,
    project: P,
    s: f32,
    t: f32,
}

struct Riser {
    index: usize,
    seed: f32,
    k: f32,
    alpha: f32,
}

impl<P: Fn(Vec3) -> Pos2> Stage<'_, P> {
    fn at(&self, v: Vec3) -> Pos2 {
        (self.project)(v)
    }

    fn text(&self, at: Pos2, size: f32, text: &str, color: Color32) {
        let font = FontId::monospace((size * self.s).round().max(7.0));
        self.p.text(at, Align2::CENTER_CENTER, text, font, color);
    }

    fn risers(&self, count: usize, period: f32, mut each: impl FnMut(Riser)) {
        for index in 0..count {
            let u = self.t / period + index as f32 / count as f32;
            if u < index as f32 / count as f32 + 0.02 {
                continue;
            }
            let k = frac(u);
            each(Riser {
                index,
                seed: u.floor() * count as f32 + index as f32,
                k,
                alpha: sstep(0.0, 0.18, k) * (1.0 - sstep(0.6, 1.0, k)),
            });
        }
    }
}

pub fn paint(
    painter: &Painter,
    pose: &Pose,
    anchors: &Anchors,
    project: impl Fn(Vec3) -> Pos2,
    s: f32,
) {
    if pose.fx_level <= 0.01 {
        return;
    }
    let mut faded = painter.clone();
    faded.multiply_opacity(pose.fx_level.min(1.0));
    let stage = Stage {
        p: &faded,
        anchors,
        project,
        s,
        t: pose.clock,
    };
    match pose.fx {
        Fx::None => {}
        Fx::Think => stage.think(),
        Fx::Sparks(_) => stage.sparks(),
        Fx::Alert { hop } => stage.alert(hop),
        Fx::Party { age, id } => stage.party(age, id),
        Fx::Zzz => stage.zzz(),
        Fx::Code => stage.code(),
        Fx::Notes => stage.notes(),
        Fx::Steam => stage.steam(),
        Fx::Score => stage.score(),
        Fx::Questions => stage.questions(),
        Fx::Shine { power } => stage.shine(power),
        Fx::Rings { age } => stage.rings(age),
        Fx::Ripples(_) => stage.ripples(),
        Fx::Confetti { age, id } => stage.confetti(age, id),
        Fx::Glint { age } => stage.glint(age),
        Fx::Dream => stage.dream(),
        Fx::Snot { size, pop } => stage.snot(size, pop),
        Fx::Wind { dir } => stage.wind(dir),
        Fx::Bubbles => stage.bubbles(),
        Fx::Signal { bars, lost } => stage.signal(bars, lost),
        Fx::Burst { age } => stage.burst(age),
        Fx::Toot { age, id } => stage.toot(age, id),
    }
}
