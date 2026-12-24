use glam::{Mat3, Mat4, Quat, Vec3, vec3};

use crate::mascot::animation::pose::{Fx, GRIP, Gait, GaitDir, Hold, PALM, Pose, REST_H, side};
use crate::mascot::model::props::{self, Kit};
use crate::mascot::model::shapes::material::{CLAW, EYE, LEG, Material, SHELL};
use crate::mascot::motion::math::{PI, clamp, frac, nrm, rot_axis, sstep};

const MIN_PROP: f32 = 0.02;
const FOOT_R: f32 = 1.05;
const LEGS: [(Vec3, f32); 3] = [
    (Vec3::new(0.55, -0.1, 0.25), 1.05),
    (Vec3::new(0.62, -0.1, 0.0), 1.5),
    (Vec3::new(0.52, -0.1, -0.25), 1.95),
];
const ARM_ANCHOR: Vec3 = Vec3::new(0.86, 0.02, 0.22);
const ARM_A: f32 = 0.32;
const ARM_B: f32 = 0.28;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MeshKind {
    Shell,
    Sphere,
    Capsule,
    Slab,
    Drum,
    Arch,
}

#[derive(Clone, Copy, Debug)]
pub struct Part {
    pub mesh: MeshKind,
    pub model: Mat4,
    pub normal: Mat3,
    pub limb: Option<[f32; 4]>,
    pub bend: f32,
    pub phase: f32,
    pub mat: Material,
}

impl Part {
    pub fn plain(mesh: MeshKind, model: Mat4, mat: Material) -> Self {
        Self {
            mesh,
            model,
            normal: normal_matrix(model),
            limb: None,
            bend: 0.0,
            phase: 0.0,
            mat,
        }
    }
}

pub struct Anchors {
    pub head: Vec3,
    pub above: Vec3,
    pub top: Vec3,
    pub center: Vec3,
    pub prop: Vec3,
    pub impacts: Vec<(f32, f32, Vec3)>,
}

pub struct Scene {
    pub parts: Vec<Part>,
    pub blobs: Vec<[f32; 4]>,
    pub anchors: Anchors,
    pub up: Vec3,
}

pub fn normal_matrix(m: Mat4) -> Mat3 {
    Mat3::from_mat4(m).inverse().transpose()
}

fn basis(x: Vec3, y: Vec3, z: Vec3, o: Vec3) -> Mat4 {
    Mat4::from_cols(x.extend(0.0), y.extend(0.0), z.extend(0.0), o.extend(1.0))
}

fn ik2(a: Vec3, target: Vec3, la: f32, lb: f32, pole: Vec3) -> Vec3 {
    let d = target - a;
    let dist0 = if d.length() > 0.0 { d.length() } else { 1e-4 };
    let dn = d / dist0;
    let dist = clamp(dist0, (la - lb).abs() + 1e-3, la + lb - 1e-3);
    let along = (la * la - lb * lb + dist * dist) / (2.0 * dist);
    let h = (la * la - along * along).max(0.0).sqrt();
    let p = pole - dn * pole.dot(dn);
    let p = if p.length() < 1e-4 {
        Vec3::Y
    } else {
        p.normalize()
    };
    a + dn * along + p * h
}

#[allow(clippy::too_many_arguments)]
pub fn limb(
    out: &mut Vec<Part>,
    a: Vec3,
    b: Vec3,
    r0: f32,
    r1: f32,
    flat_axis: Vec3,
    flat: f32,
    mat: Material,
    bend: f32,
) {
    let d = b - a;
    let len = d.length().max(1e-4);
    let y = d / len;
    let mut z = flat_axis - y * flat_axis.dot(y);
    if z.length() < 0.15 {
        z = Vec3::Z - y * y.z;
    }
    if z.length() < 0.15 {
        z = Vec3::X - y * y.x;
    }
    let z = nrm(z);
    let x = y.cross(z);
    let model = basis(x, y, z, a);
    out.push(Part {
        limb: Some([r0, r1, len, flat]),
        bend,
        ..Part::plain(MeshKind::Capsule, model, mat)
    });
}

#[allow(clippy::too_many_arguments)]
fn ellipsoid(out: &mut Vec<Part>, c: Vec3, x: Vec3, y: Vec3, z: Vec3, r: Vec3, mat: Material) {
    let model = basis(x * r.x, y * r.y, z * r.z, c);
    out.push(Part::plain(MeshKind::Sphere, model, mat));
}

fn gait_offset(g: Option<Gait>, i: usize, s: f32, foot: Vec3) -> (Vec3, f32) {
    let Some(g) = g.filter(|g| g.amp > 0.0) else {
        return (Vec3::ZERO, 0.0);
    };
    let group = ((i + usize::from(s > 0.0)) % 2) as f32;
    let ph = frac(g.phase + group * 0.5 + i as f32 * 0.07);
    let (o, lift) = if ph < 0.4 {
        (
            -1.0 + 2.0 * sstep(0.0, 1.0, ph / 0.4),
            (ph / 0.4 * PI).sin() * g.lift,
        )
    } else {
        (1.0 - 2.0 * (ph - 0.4) / 0.6, 0.0)
    };
    let dir = match g.dir {
        GaitDir::Side => Vec3::X,
        GaitDir::Turn => {
            let r = nrm(vec3(foot.x, 0.0, foot.z));
            vec3(r.z, 0.0, -r.x)
        }
    };
    (dir * (o * g.amp * g.sign), lift)
}

pub fn scene(p: &Pose) -> Scene {
    let mut out = Vec::with_capacity(48);
    let b = p.body;
    let br = b.frame();
    let bm = b.squashed();
    let ground = b.ground();
    let bp = |v: Vec3| bm.transform_point3(v);
    let bd = |v: Vec3| nrm(br.transform_vector3(v));
    let (up, bx, bz) = (bd(Vec3::Y), bd(Vec3::X), bd(Vec3::Z));

    out.push(Part::plain(MeshKind::Shell, bm, SHELL));

    for (e, eye) in p.eye.iter().enumerate() {
        let s = side(e);
        let x = s * 0.22 + 0.05 * clamp(eye.yaw, -1.0, 1.0);
        let y = 0.25 - 0.04 * clamp(eye.pitch, -1.0, 1.0);
        let z = 0.8 * (1.0 - x * x - (y / 0.66) * (y / 0.66)).max(0.0).sqrt() - 0.035;
        ellipsoid(
            &mut out,
            bp(vec3(x, y, z)),
            bx,
            up,
            bz,
            vec3(0.115, 0.14 * eye.open, 0.09),
            EYE,
        );
    }

    let mut tips = Vec::new();
    let mut grips = [Vec3::ZERO; 2];
    for (c, claw) in p.claw.iter().enumerate() {
        let s = side(c);
        let a = vec3(s * ARM_ANCHOR.x, ARM_ANCHOR.y, ARM_ANCHOR.z);
        let k = ik2(a, claw.w, ARM_A, ARM_B, nrm(vec3(s, -0.6, -0.2)));
        let wrist = k + nrm(claw.w - k) * ARM_B;
        let (aw, kw, ww) = (bp(a), bp(k), bp(wrist));
        limb(&mut out, aw, kw, 0.085, 0.08, up, 0.9, CLAW, 0.0);
        limb(&mut out, kw, ww, 0.08, 0.09, up, 0.9, CLAW, 0.0);
        let d = bd(claw.d);
        let mut u = bz - d * bz.dot(d);
        if u.length() < 0.2 {
            u = up - d * up.dot(d);
        }
        let u = rot_axis(nrm(u), d, s * claw.roll);
        let sv = u.cross(d);
        let palm = ww + d * PALM;
        grips[c] = palm + d * (GRIP - PALM);
        ellipsoid(&mut out, palm, u, d, sv, vec3(0.17, 0.21, 0.13), CLAW);
        let lo = palm + d * 0.12 - sv * 0.07;
        let hi = palm + d * 0.12 + sv * 0.07;
        let half = 0.22 + claw.open * 0.5;
        let ld = rot_axis(d, u, -half);
        let hd = rot_axis(d, u, half);
        limb(
            &mut out,
            lo,
            lo + ld * 0.3,
            0.09,
            0.034,
            u,
            0.8,
            CLAW,
            -0.62,
        );
        limb(&mut out, hi, hi + hd * 0.3, 0.09, 0.034, u, 0.8, CLAW, 0.62);
        tips.push(lo + ld * 0.3);
    }

    let mut feet = Vec::new();
    for sidx in 0..2 {
        let s = side(sidx);
        for (i, &(hip, angle)) in LEGS.iter().enumerate() {
            let idx = sidx * LEGS.len() + i;
            let h = bp(vec3(s * hip.x, hip.y, hip.z));
            let r = FOOT_R * p.spread * (1.0 - p.air * 0.2);
            let foot = vec3(s * angle.sin() * r, 0.0, angle.cos() * r);
            let (off, glift) = gait_offset(p.gait, i, s, foot);
            let foot = foot + off;
            let lift = glift + p.tap[idx] + p.air * 0.9;
            let f = ground.transform_point3(vec3(foot.x, lift, foot.z));
            let outw = nrm(vec3(f.x - h.x, 0.0, f.z - h.z));
            let ankle_target = f + vec3(0.0, 0.13, 0.0) - outw * 0.09;
            let knee = ik2(h, ankle_target, 0.24, 0.22, Vec3::Y);
            let ankle = knee + nrm(ankle_target - knee) * 0.22;
            let tip = ankle + (f - ankle_target);
            let flat = nrm(outw.cross(Vec3::Y));
            limb(&mut out, h, knee, 0.075, 0.068, flat, 0.85, LEG, 0.0);
            limb(&mut out, knee, ankle, 0.068, 0.058, flat, 0.85, LEG, 0.0);
            limb(&mut out, ankle, tip, 0.056, 0.026, flat, 0.85, LEG, 0.0);
            feet.push(tip);
        }
    }

    let hb = REST_H + b.y;
    let mut blobs = vec![[
        b.x,
        b.z,
        1.0,
        0.55 * clamp(1.15 - (hb - REST_H) * 1.6, 0.2, 1.1),
    ]];
    for f in &feet {
        blobs.push([f.x, f.z, 0.12, 0.5 * clamp(1.0 - f.y * 6.0, 0.0, 1.0)]);
    }
    for tp in &tips {
        if tp.y < 0.3 {
            blobs.push([tp.x, tp.z, 0.15, 0.5 * (1.0 - tp.y / 0.3)]);
        }
    }

    let body_turn = Quat::from_mat4(&br);
    let mut focus = None;
    for prop in p.props.iter().filter(|prop| prop.size > MIN_PROP) {
        let turn = Quat::from_euler(glam::EulerRot::YXZ, prop.turn.y, prop.turn.x, prop.turn.z);
        let local = Mat4::from_rotation_translation(turn, prop.at);
        let frame = match prop.on {
            Hold::Body => {
                Mat4::from_rotation_translation(body_turn, bp(prop.at)) * Mat4::from_quat(turn)
            }
            Hold::Ground => ground * local,
            Hold::World => local,
            Hold::Grip(c) => Mat4::from_rotation_translation(body_turn, grips[c]) * local,
        };
        let mut kit = Kit::new(&mut out, &mut blobs, frame, prop.size, p.clock);
        props::build(&mut kit, prop.kind);
        focus.get_or_insert(frame.transform_point3(props::focus(prop.kind)));
    }

    let impacts = match &p.fx {
        Fx::Sparks(list) | Fx::Ripples(list) => {
            list.iter().map(|im| (im.id, im.age, bp(im.at))).collect()
        }
        Fx::Snot { .. } => vec![(0.0, 0.0, bp(vec3(0.07, 0.13, 0.84)))],
        _ => Vec::new(),
    };
    Scene {
        parts: out,
        blobs,
        anchors: Anchors {
            head: bp(vec3(0.0, 0.6, 0.35)),
            above: bp(vec3(0.3, 0.95, 0.2)),
            top: bp(vec3(0.0, 0.95, 0.25)),
            center: vec3(b.x, REST_H + 1.0, b.z),
            prop: focus.unwrap_or_else(|| bp(vec3(0.0, 0.95, 0.25))),
            impacts,
        },
        up,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mascot::MascotState;
    use crate::mascot::animation::acts::{self, Act};
    use crate::mascot::animation::pose::blend::blend;
    use crate::mascot::model::scene::camera::view_proj;
    use crate::mascot::render::gpu::pipeline::{MAX_BLOBS, MAX_PARTS};

    fn all_acts() -> Vec<(Act, f32)> {
        MascotState::ALL
            .into_iter()
            .flat_map(|s| acts::for_state(s).iter().map(move |a| (*a, s.direction())))
            .collect()
    }

    fn check(s: &Scene, what: &str) {
        assert!(s.parts.len() >= 1 + 2 + 2 * 5 + 6 * 3, "{what}");
        assert!(s.parts.len() <= MAX_PARTS, "{what}: {}", s.parts.len());
        assert!(s.blobs.len() <= MAX_BLOBS, "{what}: {}", s.blobs.len());
        assert!(s.anchors.prop.is_finite(), "{what}");
        for part in &s.parts {
            assert!(part.model.is_finite(), "{what}");
            assert!(part.normal.is_finite(), "{what}: {part:?}");
        }
    }

    #[test]
    fn every_act_builds_a_scene() {
        for (act, dir) in all_acts() {
            for i in 0..=120 {
                let t = act.secs() * i as f32 / 120.0;
                check(&scene(&act.pose(t, dir)), &format!("{act:?} at {t}"));
            }
        }
    }

    #[test]
    fn every_change_of_act_builds_a_scene() {
        for (a, dir) in all_acts() {
            for (b, _) in all_acts() {
                for i in 0..=8 {
                    let k = i as f32 / 8.0;
                    let from = a.pose(a.secs() * 0.6, dir);
                    let mix = blend(&from, b.pose(k * 0.5, dir), k, false);
                    check(&scene(&mix), &format!("{a:?} to {b:?} at {k}"));
                }
            }
        }
    }

    #[test]
    fn he_stays_on_stage() {
        let vp = view_proj();
        for (act, dir) in all_acts() {
            for i in 0..=60 {
                let t = act.secs() * i as f32 / 60.0;
                for part in &scene(&act.pose(t, dir)).parts {
                    let c = vp * part.model.w_axis;
                    let (x, y) = (c.x / c.w, c.y / c.w);
                    assert!(x.abs() < 1.0 && y.abs() < 1.0, "{act:?} at {t}: {x} {y}");
                }
            }
        }
    }
}
