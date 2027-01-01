use super::*;

#[test]
fn grabbing_puts_the_grip_on_the_point() {
    let mut p = Pose::default();
    p.body.yaw = 0.5;
    p.body.x = 0.3;
    let target = vec3(0.6, 0.5, 0.7);
    p.grab_world(1, target, vec3(0.0, 1.0, 0.3), 0.2);
    let grip = p.claw[1].w + p.claw[1].d * GRIP;
    let world = p.body.squashed().transform_point3(grip);
    assert!((world - target).length() < 1e-4);
}
