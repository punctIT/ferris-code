use wgpu::naga::front::wgsl;
use wgpu::naga::valid::{Capabilities, ValidationFlags, Validator};

use super::*;

#[test]
fn the_shaders_are_valid() {
    for painting in ["", BEACH, LIGHTS] {
        let source = [SHARED, painting].concat();
        let module = wgsl::parse_str(&source).unwrap_or_else(|e| panic!("{e:?}"));
        let mut validator = Validator::new(ValidationFlags::all(), Capabilities::empty());
        let info = validator.validate(&module);
        assert!(info.is_ok(), "{info:?}");
    }
}

#[test]
fn it_is_drawn_again_only_when_it_would_look_different() {
    let scene = |time, presence| Act {
        play: Play::Beach,
        scene: Scene {
            canvas: [1440.0, 960.0],
            origin: [280.0, 44.0],
            size: [1160.0, 916.0],
            time,
            presence,
            ..Scene::zeroed()
        },
    };
    let drawn = scene(5.0, 1.0);
    assert!(scene(5.0 + 1.0 / 30.0, 1.0).looks_like(&drawn));
    assert!(!scene(5.0 + 2.0 / 30.0, 1.0).looks_like(&drawn));
    assert!(!scene(0.0, 1.0).looks_like(&drawn));
    assert!(!scene(5.0, 0.9).looks_like(&drawn));
    let mut wider = drawn;
    wider.scene.canvas = [1500.0, 960.0];
    assert!(!wider.looks_like(&drawn));
    let mut lights = drawn;
    lights.play = Play::Lights;
    assert!(!lights.looks_like(&drawn));
}
