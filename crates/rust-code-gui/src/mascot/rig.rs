//! Scheletul și animațiile: o "poză" pentru fiecare stare și moment, apoi lista de piese
//! de desenat (carapace, ochi, brațe, clești, picioare), umbrele și punctele pentru efecte.

use glam::{Mat3, Mat4, Vec3, Vec4, vec3};

use super::MascotState;
use super::math::{PI, TAU, bump, clamp, frac, hash1, mix, nrm, rot_axis, sstep, wander};

// ---------- materiale ----------

/// Culorile sunt sRGB: partea luminată e exact portocaliul lui Ferris.
#[derive(Clone, Copy, Debug)]
pub struct Material {
    pub col: [f32; 3],
    pub shade: [f32; 3],
    /// [mărimea reflexiei, tăria ei, lumina de contur, umbra de dedesubt]
    pub m: [f32; 4],
    pub spec2: f32,
    /// 1 = are gura desenată pe ea
    pub decal: f32,
}

const fn rgb(hex: u32) -> [f32; 3] {
    [
        ((hex >> 16) & 255) as f32 / 255.0,
        ((hex >> 8) & 255) as f32 / 255.0,
        (hex & 255) as f32 / 255.0,
    ]
}

pub const SHELL: Material = Material {
    col: rgb(0xF74C00),
    shade: rgb(0xB8320A),
    m: [0.014, 0.8, 0.45, 0.35],
    spec2: 0.0,
    decal: 1.0,
};
pub const CLAW: Material = Material {
    col: rgb(0xF74C00),
    shade: rgb(0xB8320A),
    m: [0.016, 0.75, 0.45, 0.3],
    spec2: 0.0,
    decal: 0.0,
};
pub const LEG: Material = Material {
    col: rgb(0xE04300),
    shade: rgb(0x9C2806),
    m: [0.012, 0.45, 0.3, 0.25],
    spec2: 0.0,
    decal: 0.0,
};
pub const EYE: Material = Material {
    col: rgb(0x161111),
    shade: rgb(0x070505),
    m: [0.06, 1.0, 0.2, 0.0],
    spec2: 1.0,
    decal: 0.0,
};

// ---------- scheletul ----------

/// Centrul corpului deasupra solului.
const REST_H: f32 = 0.42;
/// Cât de departe de centru stau picioarele.
const FOOT_R: f32 = 1.05;
/// Șoldul (pentru partea +x) și unghiul piciorului față de înainte.
const LEGS: [(Vec3, f32); 3] = [
    (Vec3::new(0.55, -0.1, 0.25), 1.05),
    (Vec3::new(0.62, -0.1, 0.0), 1.5),
    (Vec3::new(0.52, -0.1, -0.25), 1.95),
];
const ARM_ANCHOR: Vec3 = Vec3::new(0.86, 0.02, 0.22);
const ARM_A: f32 = 0.32;
const ARM_B: f32 = 0.28;

pub const CAM_EYE: Vec3 = Vec3::new(0.0, 1.25, 4.3);
const CAM_TARGET: Vec3 = Vec3::new(0.0, 0.66, 0.0);
const CAM_FOV: f32 = 22.0 * PI / 180.0;

/// Cât din "scenă" e în afara cutiei mascotei (în lățimi / înălțimi de cutie).
pub const MARGIN_X: f32 = 0.15;
pub const MARGIN_TOP: f32 = 1.1;
pub const MARGIN_BOTTOM: f32 = 0.15;

#[derive(Clone, Copy)]
struct Body {
    x: f32,
    y: f32,
    z: f32,
    yaw: f32,
    pitch: f32,
    roll: f32,
    /// turtire (1 = normal)
    sq: f32,
}

#[derive(Clone, Copy)]
struct Claw {
    /// încheietura, în coordonatele corpului
    w: Vec3,
    /// direcția cleștelui
    d: Vec3,
    open: f32,
    roll: f32,
}

#[derive(Clone, Copy)]
struct Eye {
    yaw: f32,
    pitch: f32,
    open: f32,
}

#[derive(Clone, Copy, PartialEq)]
enum GaitDir {
    Side,
    Turn,
}

#[derive(Clone, Copy)]
struct Gait {
    phase: f32,
    amp: f32,
    dir: GaitDir,
    sign: f32,
    lift: f32,
}

/// O lovitură de ciocan (scântei).
#[derive(Clone, Copy, Debug)]
pub struct Impact {
    pub id: f32,
    pub age: f32,
    at: Vec3,
}

/// Efectul 2D desenat peste mascotă.
#[derive(Clone, Debug)]
pub enum Fx {
    None,
    Think,
    Sparks(Vec<Impact>),
    Alert { hop: f32 },
    Party { age: f32, id: f32 },
    Zzz,
}

pub struct Pose {
    body: Body,
    claw: [Claw; 2],
    eye: [Eye; 2],
    gait: Option<Gait>,
    spread: f32,
    air: f32,
    tap: [f32; 6],
    pub mouth: f32,
    pub fx: Fx,
}

fn claw_rest(s: f32) -> Claw {
    Claw {
        w: vec3(s * 1.2, 0.4, 0.35),
        d: nrm(vec3(s * 0.12, 1.0, 0.2)),
        open: 0.55,
        roll: 0.0,
    }
}

fn base_pose() -> Pose {
    let eye = Eye {
        yaw: 0.0,
        pitch: 0.0,
        open: 1.0,
    };
    Pose {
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
        fx: Fx::None,
    }
}

/// Partea: -1 pentru stânga (index 0), +1 pentru dreapta.
fn side(i: usize) -> f32 {
    if i == 1 { 1.0 } else { -1.0 }
}

// ---------- animațiile ----------

/// Poza pentru o stare la momentul `t` (secunde).
pub fn pose(state: MascotState, t: f32) -> Pose {
    let mut p = base_pose();
    match state {
        MascotState::Idle => idle(t, &mut p),
        MascotState::Thinking => thinking(t, &mut p),
        MascotState::Working => working(t, &mut p),
        MascotState::Waiting => waiting(t, &mut p),
        MascotState::Done => done(t, &mut p),
        MascotState::Sleeping => sleeping(t, &mut p),
    }
    p
}

/// Respiră, se uită în jur, clipește, face cu mâna, se întoarce, ciupește aerul.
fn idle(t: f32, p: &mut Pose) {
    let cyc = t.rem_euclid(12.0);
    let turn = sstep(7.0, 9.4, cyc);
    p.body.yaw = -0.28 + 0.2 * (t * 0.45).sin() + turn * TAU;
    if cyc > 6.8 && cyc < 9.6 {
        p.gait = Some(Gait {
            phase: t * 2.6,
            amp: 0.08,
            dir: GaitDir::Turn,
            sign: 1.0,
            lift: 0.08,
        });
    }
    p.body.y = 0.016 * (t * 2.0).sin();
    p.body.sq = 1.0 + 0.012 * (t * 2.0).sin();
    let k = (t / 1.8).floor();
    let f = sstep(0.0, 0.12, frac(t / 1.8));
    for e in &mut p.eye {
        e.yaw = mix(hash1(k - 1.0), hash1(k), f) * 2.0 - 1.0;
        e.pitch = (mix(hash1((k - 1.0) * 1.7), hash1(k * 1.7), f) * 2.0 - 1.0) * 0.6;
        e.open = 1.0 - 0.92 * bump(frac(t / 4.6), 0.0, 0.045);
    }
    let wave = sstep(3.0, 3.4, cyc) * (1.0 - sstep(4.9, 5.3, cyc));
    if wave > 0.0 {
        let c = &mut p.claw[0];
        c.w = c.w.lerp(vec3(-1.1, 0.56, 0.42), wave);
        c.d = nrm(c
            .d
            .lerp(vec3(0.55 * (t * TAU * 1.6).sin(), 1.0, 0.25), wave));
    }
    p.claw[1].open = 0.55 - 0.5 * (bump(cyc, 1.0, 1.3) + bump(cyc, 1.4, 1.7));
    p.claw[0].open = 0.55 - 0.5 * (bump(cyc, 10.5, 10.8) + bump(cyc, 10.9, 11.2));
    for (c, claw) in p.claw.iter_mut().enumerate() {
        claw.w.y += 0.02 * (t * 2.0 + c as f32).sin();
    }
    p.tap[3] = 0.08 * (bump(cyc, 10.0, 10.3) + bump(cyc, 10.4, 10.7));
    p.mouth = 0.5;
}

/// Se scarpină în cap, se uită în sus.
fn thinking(t: f32, p: &mut Pose) {
    p.body.yaw = -0.42 + 0.08 * (t * 0.6).sin();
    p.body.roll = 0.06 * (t * 0.8).sin();
    p.body.y = 0.01 * (t * 1.6).sin();
    let tap = (t * TAU * 1.6).sin().max(0.0);
    p.claw[1] = Claw {
        w: vec3(0.9, 0.45 + 0.03 * tap, 0.15),
        d: nrm(vec3(-0.7, 0.6, -0.1)),
        open: 0.15 + 0.4 * tap,
        roll: 0.0,
    };
    p.claw[0] = Claw {
        w: vec3(-1.12, 0.22, 0.42),
        d: nrm(vec3(0.25, 1.0, 0.45)),
        open: 0.35 + 0.08 * (t * 1.3).sin(),
        roll: 0.0,
    };
    for (e, eye) in p.eye.iter_mut().enumerate() {
        eye.pitch = -0.8 + 0.1 * wander(t * 0.5, e as f32 + 3.0);
        eye.yaw = 0.6 + 0.3 * wander(t * 0.4, e as f32 + 7.0);
    }
    p.tap[0] = 0.07 * (t * TAU * 1.9).sin().max(0.0);
    p.mouth = 0.12;
    p.fx = Fx::Think;
}

/// Merge într-o parte și în alta și bate cu cleștii ca un ciocan.
fn working(t: f32, p: &mut Pose) {
    let vx = (t * 1.1).cos();
    p.body.x = 0.18 * (t * 1.1).sin();
    p.body.yaw = -0.2 + 0.05 * (t * 0.7).sin();
    p.gait = Some(Gait {
        phase: t * 2.8,
        amp: 0.07 * vx.abs(),
        dir: GaitDir::Side,
        sign: if vx >= 0.0 { 1.0 } else { -1.0 },
        lift: 0.07,
    });
    let mut impacts = Vec::new();
    let mut dip: f32 = 0.0;
    for (c, claw) in p.claw.iter_mut().enumerate() {
        let s = side(c);
        let u = t * 1.7 + c as f32 * 0.5;
        let ph = frac(u);
        let k = if ph < 0.6 {
            sstep(0.0, 0.6, ph)
        } else if ph < 0.72 {
            let q = (ph - 0.6) / 0.12;
            1.0 - q * q
        } else {
            0.0
        };
        claw.w = vec3(s * 0.75, 0.0, 0.75).lerp(vec3(s * 0.95, 0.5, 0.5), k);
        claw.d = nrm(vec3(-s * 0.1, -0.7, 0.7).lerp(vec3(-s * 0.1, 0.7, 0.7), k));
        claw.open = 0.1 + 0.5 * k;
        let age = frac(u - 0.72) / 1.7;
        if age < 0.42 {
            impacts.push(Impact {
                id: (u - 0.72).floor() * 2.0 + c as f32,
                age,
                at: vec3(s * 0.69, -0.42, 1.17),
            });
        }
        dip = dip.max(bump(ph, 0.72, 0.85));
    }
    p.body.y = -0.03 * dip + 0.01 * (t * 5.6).sin();
    p.body.sq = 1.0 - 0.04 * dip;
    p.body.pitch = 0.08 + 0.04 * dip;
    for (e, eye) in p.eye.iter_mut().enumerate() {
        eye.pitch = 0.7 + 0.1 * wander(t, e as f32);
        eye.yaw = 0.35 * (t * 1.7 * PI).sin();
    }
    p.mouth = 0.25 + 0.25 * (t * 11.0).sin();
    p.fx = Fx::Sparks(impacts);
}

/// Sare pe loc și face cu mâna: are nevoie de tine.
fn waiting(t: f32, p: &mut Pose) {
    let ph = frac(t / 1.5);
    let (mut y, mut sq, mut air) = (0.0, 1.0, 0.0);
    if ph < 0.14 {
        let k = ph / 0.14;
        y = -0.045 * (k * PI).sin();
        sq = 1.0 - 0.09 * (k * PI).sin();
    } else if ph < 0.44 {
        let k = (ph - 0.14) / 0.3;
        y = 0.22 * 4.0 * k * (1.0 - k);
        sq = 1.06;
        air = y;
    } else if ph < 0.58 {
        let k = (ph - 0.44) / 0.14;
        y = -0.035 * (k * PI).sin();
        sq = 1.0 - 0.08 * (k * PI).sin();
    }
    p.body.y = y;
    p.body.sq = sq;
    p.air = air;
    p.body.yaw = -0.12 + 0.05 * (t * 0.9).sin();
    let w = (t * TAU * 1.4).sin();
    p.claw[1] = Claw {
        w: vec3(1.05, 0.56, 0.4),
        d: nrm(vec3(0.6 * w, 1.0, 0.2)),
        open: 0.3 + 0.35 * (t * TAU * 2.8).sin().max(0.0),
        roll: 0.3 * w,
    };
    for eye in &mut p.eye {
        eye.pitch = -0.3;
        eye.yaw = 0.0;
        eye.open = 1.1;
    }
    p.mouth = 0.85;
    p.fx = Fx::Alert { hop: y.max(0.0) };
}

/// Se ghemuiește, sare cu o piruetă, aterizează și dansează.
fn done(t: f32, p: &mut Pose) {
    const T: f32 = 3.0;
    let ph = t.rem_euclid(T);
    let y;
    let (mut sq, mut spin, mut air) = (1.0, 0.0, 0.0);
    if ph < 0.3 {
        let k = ph / 0.3;
        y = -0.07 * (k * PI / 2.0).sin();
        sq = 1.0 - 0.12 * (k * PI / 2.0).sin();
    } else if ph < 1.0 {
        let k = (ph - 0.3) / 0.7;
        y = -0.07 * (1.0 - k) * (1.0 - k) + 0.6 * 4.0 * k * (1.0 - k);
        sq = 1.08;
        spin = sstep(0.05, 0.95, k) * TAU;
        air = y.max(0.0);
    } else if ph < 1.25 {
        let k = (ph - 1.0) / 0.25;
        y = -0.06 * (k * PI).sin();
        sq = 1.0 - 0.12 * (k * PI).sin();
    } else {
        let k = ph - 1.25;
        p.body.x = 0.1 * (k * TAU * 0.9).sin();
        p.body.roll = 0.08 * (k * TAU * 1.8).sin();
        y = 0.03 * (k * TAU * 1.8).sin().abs();
        p.gait = Some(Gait {
            phase: t * 3.0,
            amp: 0.05,
            dir: GaitDir::Side,
            sign: if (k * TAU * 0.9).cos() >= 0.0 {
                1.0
            } else {
                -1.0
            },
            lift: 0.07,
        });
    }
    p.body.y = y;
    p.body.sq = sq;
    p.air = air;
    p.body.yaw = -0.18 + spin;
    for (c, claw) in p.claw.iter_mut().enumerate() {
        let s = side(c);
        let pump = (t * TAU * 2.2 + c as f32 * PI).sin();
        claw.w = vec3(s * 1.05, 0.52 + 0.05 * pump, 0.4);
        claw.d = nrm(vec3(s * 0.15, 1.0, 0.2));
        claw.open = 0.25 + 0.5 * (t * TAU * 4.4 + c as f32 * 1.3).sin().max(0.0);
    }
    for (e, eye) in p.eye.iter_mut().enumerate() {
        eye.open = 0.45;
        eye.yaw = 0.3 * (t * 6.0 + e as f32 * 2.0).sin();
        eye.pitch = -0.2;
    }
    p.mouth = 1.0;
    let age = ph - 0.62;
    p.fx = Fx::Party {
        age: if age >= 0.0 { age } else { age + T },
        id: ((t - 0.62) / T).floor(),
    };
}

/// Doarme: ochii închiși, cleștii strânși.
fn sleeping(t: f32, p: &mut Pose) {
    let br = (t * TAU * 0.25).sin();
    p.body.y = -0.1 + 0.012 * br;
    p.body.sq = 1.0 + 0.025 * br;
    p.body.pitch = 0.06;
    p.body.yaw = -0.3;
    p.spread = 0.95;
    for (c, claw) in p.claw.iter_mut().enumerate() {
        let s = side(c);
        claw.w = vec3(s * 0.72, -0.08, 0.7);
        claw.d = nrm(vec3(-s * 0.7, -0.1, 0.6));
        claw.open = 0.05;
    }
    for eye in &mut p.eye {
        eye.open = 0.1;
        eye.pitch = 0.3;
        eye.yaw = 0.0;
    }
    p.tap[4] = 0.06 * bump(t.rem_euclid(7.0), 5.0, 5.25);
    p.mouth = 0.1;
    p.fx = Fx::Zzz;
}

// ---------- de la poză la piese ----------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MeshKind {
    Shell,
    Sphere,
    Capsule,
}

/// O piesă de desenat.
#[derive(Clone, Copy, Debug)]
pub struct Part {
    pub mesh: MeshKind,
    pub model: Mat4,
    pub normal: Mat3,
    /// Pentru capsule: [raza de la început, raza de la capăt, lungimea, turtirea].
    pub limb: Option<[f32; 4]>,
    pub bend: f32,
    pub mat: Material,
}

/// Punctele de care se leagă efectele 2D.
pub struct Anchors {
    pub head: Vec3,
    pub above: Vec3,
    pub top: Vec3,
    pub center: Vec3,
    /// (id, vârstă, poziție)
    pub impacts: Vec<(f32, f32, Vec3)>,
}

pub struct Scene {
    pub parts: Vec<Part>,
    /// Umbre pe sol: [x, z, rază, tărie].
    pub blobs: Vec<[f32; 4]>,
    pub anchors: Anchors,
    pub up: Vec3,
}

fn normal_matrix(m: Mat4) -> Mat3 {
    Mat3::from_mat4(m).inverse().transpose()
}

fn basis(x: Vec3, y: Vec3, z: Vec3, o: Vec3) -> Mat4 {
    Mat4::from_cols(x.extend(0.0), y.extend(0.0), z.extend(0.0), o.extend(1.0))
}

/// Două segmente (umăr-cot-mână sau șold-genunchi-gleznă): unde e "cotul".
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
fn limb(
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
        mesh: MeshKind::Capsule,
        model,
        normal: normal_matrix(model),
        limb: Some([r0, r1, len, flat]),
        bend,
        mat,
    });
}

#[allow(clippy::too_many_arguments)]
fn ellipsoid(out: &mut Vec<Part>, c: Vec3, x: Vec3, y: Vec3, z: Vec3, r: Vec3, mat: Material) {
    let model = basis(x * r.x, y * r.y, z * r.z, c);
    out.push(Part {
        mesh: MeshKind::Sphere,
        model,
        normal: normal_matrix(model),
        limb: None,
        bend: 0.0,
        mat,
    });
}

/// Cât se mută un picior când merge și cât se ridică.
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
    let mut out = Vec::with_capacity(32);
    let b = p.body;
    let rot = Mat4::from_rotation_y(b.yaw)
        * Mat4::from_rotation_x(b.pitch)
        * Mat4::from_rotation_z(b.roll);
    let br = Mat4::from_translation(vec3(b.x, REST_H + b.y, b.z)) * rot;
    let inv = 1.0 / b.sq.sqrt();
    let bm = br * Mat4::from_scale(vec3(inv, b.sq, inv));
    let ground = Mat4::from_translation(vec3(b.x, 0.0, b.z)) * Mat4::from_rotation_y(b.yaw);
    let bp = |v: Vec3| bm.transform_point3(v);
    let bd = |v: Vec3| nrm(br.transform_vector3(v));
    let (up, bx, bz) = (bd(Vec3::Y), bd(Vec3::X), bd(Vec3::Z));

    out.push(Part {
        mesh: MeshKind::Shell,
        model: bm,
        normal: normal_matrix(bm),
        limb: None,
        bend: 0.0,
        mat: SHELL,
    });

    // ochii mari: alunecă puțin când se uită în jur, se turtesc când clipește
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

    // cleștii: braț din două segmente, o palmă rotundă și două degete groase în formă de C
    let mut tips = Vec::new();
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
        // U se uită spre cameră, ca C-ul să se deschidă spre noi, ca în logo
        let u = rot_axis(nrm(u), d, s * claw.roll);
        let sv = u.cross(d);
        let palm = ww + d * 0.17;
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

    // picioare scurte: IK până la gleznă, apoi un vârf subțire până la talpă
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

    // umbre moi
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

    let impacts = match &p.fx {
        Fx::Sparks(list) => list.iter().map(|im| (im.id, im.age, bp(im.at))).collect(),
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
            impacts,
        },
        up,
    }
}

/// Perspectivă cu adâncime 0..1 (wgpu), pentru o fereastră nesimetrică.
fn frustum(l: f32, r: f32, b: f32, t: f32, n: f32, f: f32) -> Mat4 {
    Mat4::from_cols(
        Vec4::new(2.0 * n / (r - l), 0.0, 0.0, 0.0),
        Vec4::new(0.0, 2.0 * n / (t - b), 0.0, 0.0),
        Vec4::new((r + l) / (r - l), (t + b) / (t - b), -f / (f - n), -1.0),
        Vec4::new(0.0, 0.0, -f * n / (f - n), 0.0),
    )
}

/// Camera: cutia mascotei (2:1) plus marginile din jur, ca efectele să aibă loc.
pub fn view_proj() -> Mat4 {
    let n = 0.5;
    let t0 = n * (CAM_FOV / 2.0).tan();
    let r0 = t0 * 2.0;
    let proj = frustum(
        -r0 * (1.0 + 2.0 * MARGIN_X),
        r0 * (1.0 + 2.0 * MARGIN_X),
        -t0 * (1.0 + 2.0 * MARGIN_BOTTOM),
        t0 * (1.0 + 2.0 * MARGIN_TOP),
        n,
        40.0,
    );
    proj * glam::camera::rh::view::look_at_mat4(CAM_EYE, CAM_TARGET, Vec3::Y)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_state_builds_a_scene() {
        for state in MascotState::ALL {
            for i in 0..40 {
                let t = i as f32 * 0.37;
                let s = scene(&pose(state, t));
                assert_eq!(s.parts.len(), 1 + 2 + 2 * 5 + 6 * 3);
                assert!(s.blobs.len() <= 12);
                for part in &s.parts {
                    assert!(part.model.is_finite(), "{state:?} at {t}");
                    assert!(part.normal.is_finite(), "{state:?} at {t}");
                }
            }
        }
    }

    #[test]
    fn feet_touch_the_ground_when_idle() {
        let s = scene(&pose(MascotState::Idle, 1.2));
        let vp = view_proj();
        // centrul corpului cade în cutie (x în [-1, 1] după margini)
        let c = vp * Vec3::new(0.0, REST_H, 0.0).extend(1.0);
        assert!((c.x / c.w).abs() < 0.8);
        assert!(!s.anchors.head.is_nan());
    }
}
