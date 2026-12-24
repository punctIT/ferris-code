pub mod blend;

use glam::{Mat4, Vec3, vec3};

use crate::mascot::motion::math::{TAU, bump, frac, nrm};

pub const REST_H: f32 = 0.42;
pub const PALM: f32 = 0.17;
pub const GRIP: f32 = 0.44;

#[derive(Clone, Copy)]
pub struct Body {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub yaw: f32,
    pub pitch: f32,
    pub roll: f32,
    pub sq: f32,
}

#[derive(Clone, Copy)]
pub struct Claw {
    pub w: Vec3,
    pub d: Vec3,
    pub open: f32,
    pub roll: f32,
}

#[derive(Clone, Copy)]
pub struct Eye {
    pub yaw: f32,
    pub pitch: f32,
    pub open: f32,
}

#[derive(Clone, Copy, PartialEq)]
pub enum GaitDir {
    Side,
    Turn,
}

#[derive(Clone, Copy)]
pub struct Gait {
    pub phase: f32,
    pub amp: f32,
    pub dir: GaitDir,
    pub sign: f32,
    pub lift: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Impact {
    pub id: f32,
    pub age: f32,
    pub at: Vec3,
}

#[derive(Clone, Debug)]
pub enum Fx {
    None,
    Think,
    Sparks(Vec<Impact>),
    Alert { hop: f32 },
    Party { age: f32, id: f32 },
    Zzz,
    Code,
    Notes,
    Steam,
    Score,
    Questions,
    Shine { power: f32 },
    Rings { age: f32 },
    Ripples(Vec<Impact>),
    Confetti { age: f32, id: f32 },
    Glint { age: f32 },
    Dream,
    Snot { size: f32, pop: f32 },
    Wind { dir: f32 },
    Bubbles,
    Signal { bars: f32, lost: f32 },
    Burst { age: f32 },
    Toot { age: f32, id: f32 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hold {
    Body,
    Ground,
    World,
    Grip(usize),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PropKind {
    Laptop,
    Gamepad { left: f32, right: f32 },
    Mug,
    Headphones,
    Book { flip: f32 },
    Bulb { lit: f32 },
    Crate,
    Gear { teeth: usize, radius: f32 },
    Wrench { to: Vec3 },
    Sign,
    Bell { swing: f32 },
    Trophy,
    Shades,
    Popper,
    Nightcap { sway: f32 },
    Skateboard { spin: f32 },
    Balloon { hue: usize, sway: f32 },
    Cape { flutter: f32 },
    Plug { sway: f32 },
    Socket { sway: f32 },
    Antenna { lit: f32 },
    Router { up: f32, blink: f32 },
    TinCan { sway: f32 },
    Placard,
    Flag { wave: f32, lag: f32 },
    PartyHat,
    Horn { out: f32, tremble: f32 },
    Surprise { lid: f32, up: f32, lean: f32 },
}

#[derive(Clone, Copy, Debug)]
pub struct Prop {
    pub kind: PropKind,
    pub on: Hold,
    pub at: Vec3,
    pub turn: Vec3,
    pub size: f32,
}

impl Prop {
    pub fn new(kind: PropKind, on: Hold, at: Vec3) -> Self {
        Self {
            kind,
            on,
            at,
            turn: Vec3::ZERO,
            size: 1.0,
        }
    }

    pub fn turned(mut self, x: f32, y: f32, z: f32) -> Self {
        self.turn = vec3(x, y, z);
        self
    }

    pub fn sized(mut self, size: f32) -> Self {
        self.size = size;
        self
    }
}

#[derive(Clone, Copy, Default)]
pub struct Lamp {
    pub at: Vec3,
    pub color: Vec3,
    pub power: f32,
}

#[derive(Clone)]
pub struct Pose {
    pub body: Body,
    pub claw: [Claw; 2],
    pub eye: [Eye; 2],
    pub gait: Option<Gait>,
    pub spread: f32,
    pub air: f32,
    pub tap: [f32; 6],
    pub mouth: f32,
    pub props: Vec<Prop>,
    pub lamp: Lamp,
    pub fx: Fx,
    pub fx_level: f32,
    pub clock: f32,
}

pub fn side(i: usize) -> f32 {
    if i == 1 { 1.0 } else { -1.0 }
}

fn claw_rest(s: f32) -> Claw {
    Claw {
        w: vec3(s * 1.2, 0.4, 0.35),
        d: nrm(vec3(s * 0.12, 1.0, 0.2)),
        open: 0.55,
        roll: 0.0,
    }
}

impl Default for Pose {
    fn default() -> Self {
        let eye = Eye {
            yaw: 0.0,
            pitch: 0.0,
            open: 1.0,
        };
        Self {
            body: Body {
                x: 0.0,
                y: 0.0,
                z: 0.0,
                yaw: -0.28,
                pitch: 0.0,
                roll: 0.0,
                sq: 1.0,
            },
            claw: [claw_rest(-1.0), claw_rest(1.0)],
            eye: [eye, eye],
            gait: None,
            spread: 1.0,
            air: 0.0,
            tap: [0.0; 6],
            mouth: 0.5,
            props: Vec::new(),
            lamp: Lamp::default(),
            fx: Fx::None,
            fx_level: 1.0,
            clock: 0.0,
        }
    }
}

impl Body {
    pub fn frame(&self) -> Mat4 {
        Mat4::from_translation(vec3(self.x, REST_H + self.y, self.z))
            * Mat4::from_rotation_y(self.yaw)
            * Mat4::from_rotation_x(self.pitch)
            * Mat4::from_rotation_z(self.roll)
    }

    pub fn squashed(&self) -> Mat4 {
        let inv = 1.0 / self.sq.sqrt();
        self.frame() * Mat4::from_scale(vec3(inv, self.sq, inv))
    }

    pub fn ground(&self) -> Mat4 {
        Mat4::from_translation(vec3(self.x, 0.0, self.z)) * Mat4::from_rotation_y(self.yaw)
    }
}

impl Pose {
    pub fn grab(&mut self, c: usize, point: Vec3, d: Vec3, open: f32) {
        let d = nrm(d);
        self.claw[c] = Claw {
            w: point - d * GRIP,
            d,
            open,
            roll: 0.0,
        };
    }

    pub fn grab_world(&mut self, c: usize, point: Vec3, d: Vec3, open: f32) {
        let local = self.body.squashed().inverse().transform_point3(point);
        self.grab(c, local, d, open);
    }

    pub fn look(&mut self, yaw: f32, pitch: f32, open: f32) {
        self.eye = [Eye { yaw, pitch, open }; 2];
    }

    pub fn blink(&mut self, t: f32, every: f32) {
        let shut = bump(frac(t / every), 0.0, 0.18 / every);
        for eye in &mut self.eye {
            eye.open *= 1.0 - 0.92 * shut;
        }
    }

    pub fn breathe(&mut self, t: f32, rate: f32, depth: f32) {
        let b = (t * rate).sin();
        self.body.y += depth * b;
        self.body.sq += 0.8 * depth * b;
    }

    pub fn sidestep(&mut self, t: f32, velocity: f32, rate: f32) {
        self.gait = Some(Gait {
            phase: t * rate,
            amp: 0.1 * velocity.abs().min(1.2),
            dir: GaitDir::Side,
            sign: if velocity >= 0.0 { 1.0 } else { -1.0 },
            lift: 0.08,
        });
    }

    pub fn hop(&mut self, k: f32, height: f32) {
        if !(0.0..1.0).contains(&k) {
            return;
        }
        let crouch = bump(k, 0.0, 0.22) + bump(k, 0.8, 1.0);
        self.body.sq -= 0.1 * crouch;
        self.body.y -= 0.05 * crouch;
        if k > 0.22 && k < 0.8 {
            let u = (k - 0.22) / 0.58;
            let y = height * 4.0 * u * (1.0 - u);
            self.body.y += y;
            self.body.sq += 0.05 * bump(u, 0.0, 1.0);
            self.air += y;
        }
    }
}

pub fn beat(t: f32, per_second: f32) -> f32 {
    (t * per_second * TAU).sin()
}

#[cfg(test)]
mod tests {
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
}
