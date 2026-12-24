use glam::vec3;

use crate::mascot::animation::pose::{Body, Claw, Eye, Gait, Lamp, Pose, Prop};
use crate::mascot::motion::math::{angle_between, back_out, mix, nrm, sstep};

fn lerp_claw(a: Claw, b: Claw, k: f32) -> Claw {
    Claw {
        w: a.w.lerp(b.w, k),
        d: nrm(a.d.lerp(b.d, k) + vec3(0.0, 0.0, 1e-3)),
        open: mix(a.open, b.open, k),
        roll: mix(a.roll, b.roll, k),
    }
}

fn lerp_eye(a: Eye, b: Eye, k: f32) -> Eye {
    Eye {
        yaw: mix(a.yaw, b.yaw, k),
        pitch: mix(a.pitch, b.pitch, k),
        open: mix(a.open, b.open, k),
    }
}

fn lerp_body(a: Body, b: Body, k: f32) -> Body {
    Body {
        x: mix(a.x, b.x, k),
        y: mix(a.y, b.y, k),
        z: mix(a.z, b.z, k),
        yaw: b.yaw - angle_between(a.yaw, b.yaw) * (1.0 - k),
        pitch: mix(a.pitch, b.pitch, k),
        roll: mix(a.roll, b.roll, k),
        sq: mix(a.sq, b.sq, k),
    }
}

fn faded(gait: Option<Gait>, level: f32) -> Option<Gait> {
    gait.map(|g| Gait {
        amp: g.amp * level,
        lift: g.lift * level,
        ..g
    })
}

pub fn blend(from: &Pose, to: Pose, progress: f32, same_act: bool) -> Pose {
    let k = sstep(0.0, 1.0, progress);
    let leaving = 1.0 - sstep(0.0, 0.45, progress);
    let entering = sstep(0.45, 1.0, progress);
    let first_half = leaving > 0.0;

    let mut props = Vec::with_capacity(from.props.len() + to.props.len());
    if same_act {
        props.extend_from_slice(&to.props);
    } else {
        let grow = back_out((progress - 0.4) / 0.6);
        let resized = |p: &Prop, by: f32| p.sized(p.size * by);
        props.extend(from.props.iter().map(|p| resized(p, leaving)));
        props.extend(to.props.iter().map(|p| resized(p, grow)));
        props.retain(|p| p.size > 0.02);
    }

    let mut tap = to.tap;
    for (slot, old) in tap.iter_mut().zip(from.tap) {
        *slot = mix(old, *slot, k);
    }
    let gait = if first_half {
        faded(from.gait, leaving)
    } else {
        faded(to.gait, entering)
    };
    let (fx, fx_level, clock) = if same_act {
        (to.fx, to.fx_level, to.clock)
    } else if first_half {
        (from.fx.clone(), from.fx_level * leaving, from.clock)
    } else {
        (to.fx, to.fx_level * entering, to.clock)
    };
    let lamp = Lamp {
        at: from.lamp.at.lerp(to.lamp.at, k),
        color: from.lamp.color.lerp(to.lamp.color, k),
        power: mix(from.lamp.power, to.lamp.power, k),
    };

    Pose {
        body: lerp_body(from.body, to.body, k),
        claw: [
            lerp_claw(from.claw[0], to.claw[0], k),
            lerp_claw(from.claw[1], to.claw[1], k),
        ],
        eye: [
            lerp_eye(from.eye[0], to.eye[0], k),
            lerp_eye(from.eye[1], to.eye[1], k),
        ],
        gait,
        spread: mix(from.spread, to.spread, k),
        air: mix(from.air, to.air, k),
        tap,
        mouth: mix(from.mouth, to.mouth, k),
        props,
        lamp,
        fx,
        fx_level,
        clock,
    }
}

#[cfg(test)]
mod tests {
    use glam::Vec3;

    use super::*;
    use crate::mascot::animation::pose::{Hold, PropKind};
    use crate::mascot::motion::math::TAU;

    fn standing(yaw: f32) -> Pose {
        let mut p = Pose::default();
        p.body.yaw = yaw;
        p
    }

    #[test]
    fn blending_starts_and_ends_on_the_poses() {
        let from = standing(0.3 + TAU);
        let near = |a: f32, b: f32| angle_between(a, b).abs() < 1e-4;
        assert!(near(blend(&from, standing(-0.4), 0.0, false).body.yaw, 0.3));
        assert!(near(
            blend(&from, standing(-0.4), 1.0, false).body.yaw,
            -0.4
        ));
        let mid = blend(&from, standing(-0.4), 0.5, false).body.yaw;
        assert!((mid - -0.05).abs() < 1e-3, "{mid}");
    }

    #[test]
    fn props_leave_before_new_ones_arrive() {
        let mut from = Pose::default();
        from.props
            .push(Prop::new(PropKind::Mug, Hold::Body, Vec3::ZERO));
        let mut to = Pose::default();
        to.props
            .push(Prop::new(PropKind::Sign, Hold::Body, Vec3::ZERO));
        let kinds = |k: f32| {
            blend(&from, to.clone(), k, false)
                .props
                .iter()
                .map(|p| p.kind)
                .collect::<Vec<_>>()
        };
        assert_eq!(kinds(0.1), [PropKind::Mug]);
        assert_eq!(kinds(0.9), [PropKind::Sign]);
    }
}
