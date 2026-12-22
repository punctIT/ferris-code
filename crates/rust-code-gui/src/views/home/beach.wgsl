struct Scene {
    canvas: vec2f,
    origin: vec2f,
    size: vec2f,
    time: f32,
    presence: f32,
    light: f32,
    hush: f32,
}

@group(0) @binding(0) var<uniform> scene: Scene;
@group(0) @binding(1) var drawn: texture_2d<f32>;
@group(0) @binding(2) var smooth_edges: sampler;

struct Corner {
    @builtin(position) clip: vec4f,
    @location(0) at: vec2f,
}

@vertex
fn corner(@builtin(vertex_index) index: u32) -> Corner {
    let uv = vec2f(f32((index << 1u) & 2u), f32(index & 2u));
    return Corner(vec4f(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, 0.0, 1.0), uv * scene.canvas - scene.origin);
}

const TAU = 6.2831853;

const EDGE = 1.5;
const BLUR = 2.4;
const FROST = 12.0;

fn tone(dark: vec3f, light: vec3f) -> vec3f {
    return mix(dark, light, scene.light);
}

fn night_tone() -> vec3f { return tone(vec3f(0.078, 0.075, 0.071), vec3f(0.984, 0.973, 0.953)); }
fn dusk_tone() -> vec3f { return tone(vec3f(0.315, 0.135, 0.080), vec3f(0.985, 0.845, 0.715)); }
fn cloud_tone() -> vec3f { return tone(vec3f(0.440, 0.200, 0.120), vec3f(1.000, 0.935, 0.870)); }
fn sun_low_tone() -> vec3f { return tone(vec3f(0.850, 0.365, 0.150), vec3f(1.000, 0.760, 0.380)); }
fn sun_high_tone() -> vec3f { return tone(vec3f(0.960, 0.520, 0.215), vec3f(1.000, 0.880, 0.560)); }
fn glow_tone() -> vec3f { return tone(vec3f(0.969, 0.420, 0.140), vec3f(0.520, 0.400, 0.200)); }
fn sea_far_tone() -> vec3f { return tone(vec3f(0.150, 0.125, 0.125), vec3f(0.590, 0.760, 0.770)); }
fn sea_near_tone() -> vec3f { return tone(vec3f(0.095, 0.180, 0.195), vec3f(0.440, 0.725, 0.745)); }
fn shallow_tone() -> vec3f { return tone(vec3f(0.215, 0.260, 0.240), vec3f(0.680, 0.865, 0.830)); }
fn foam_tone() -> vec3f { return tone(vec3f(0.870, 0.790, 0.700), vec3f(1.000, 0.992, 0.970)); }
fn sand_lit_tone() -> vec3f { return tone(vec3f(0.400, 0.262, 0.170), vec3f(0.960, 0.875, 0.745)); }
fn sand_dim_tone() -> vec3f { return tone(vec3f(0.165, 0.110, 0.080), vec3f(0.900, 0.790, 0.640)); }
fn sand_wet_tone() -> vec3f { return tone(vec3f(0.205, 0.140, 0.112), vec3f(0.800, 0.700, 0.580)); }
fn sand_wall_tone() -> vec3f { return tone(vec3f(0.400, 0.262, 0.170), vec3f(0.840, 0.700, 0.520)); }
fn sand_hole_tone() -> vec3f { return tone(vec3f(0.102, 0.068, 0.050), vec3f(0.480, 0.360, 0.250)); }
fn pole_tone() -> vec3f { return tone(vec3f(0.500, 0.360, 0.235), vec3f(0.720, 0.560, 0.400)); }
fn cloth_warm_tone() -> vec3f { return tone(vec3f(0.700, 0.265, 0.110), vec3f(0.940, 0.430, 0.230)); }
fn cloth_pale_tone() -> vec3f { return tone(vec3f(0.640, 0.535, 0.425), vec3f(1.000, 0.960, 0.895)); }
fn cloth_cool_tone() -> vec3f { return tone(vec3f(0.140, 0.270, 0.285), vec3f(0.330, 0.640, 0.680)); }
fn star_tone() -> vec3f { return tone(vec3f(0.690, 0.300, 0.165), vec3f(0.930, 0.500, 0.320)); }
fn crab_tone() -> vec3f { return tone(vec3f(0.820, 0.300, 0.100), vec3f(0.930, 0.390, 0.170)); }

const PUPIL = vec3f(0.078, 0.075, 0.071);

const HORIZON = 0.5;
const SUN_AT = 0.9;
const SUN_RADIUS = 48.0;
const SUNSET = 120.0;
const REACH = 30.0;
const RISE = 0.36;

fn cycle(secs: f32) -> f32 {
    return fract(scene.time / secs);
}

fn sway(secs: f32, phase: f32) -> f32 {
    return sin(TAU * cycle(secs) + phase);
}

fn hash(p: vec2f) -> f32 {
    var q = fract(vec3f(p.xyx) * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}

fn noise(p: vec2f) -> f32 {
    let cell = floor(p);
    let f = fract(p);
    let k = f * f * (3.0 - 2.0 * f);
    let top = mix(hash(cell), hash(cell + vec2f(1.0, 0.0)), k.x);
    let bottom = mix(hash(cell + vec2f(0.0, 1.0)), hash(cell + vec2f(1.0, 1.0)), k.x);
    return mix(top, bottom, k.y);
}

fn inside(distance: f32, blur: f32) -> f32 {
    return 1.0 - smoothstep(-blur, blur, distance);
}

fn turned(p: vec2f, angle: f32) -> vec2f {
    let c = cos(angle);
    let s = sin(angle);
    return vec2f(c * p.x + s * p.y, c * p.y - s * p.x);
}

fn box(p: vec2f, half: vec2f, round: f32) -> f32 {
    let q = abs(p) - half + round;
    return length(max(q, vec2f(0.0))) + min(max(q.x, q.y), 0.0) - round;
}

fn segment(p: vec2f, a: vec2f, b: vec2f) -> f32 {
    let along = clamp(dot(p - a, b - a) / dot(b - a, b - a), 0.0, 1.0);
    return length(p - a - along * (b - a));
}

fn sun_center() -> vec2f {
    return vec2f(SUN_AT * scene.size.x, HORIZON * scene.size.y - 16.0 + SUNSET * (1.0 - scene.presence));
}

fn sky(p: vec2f) -> vec3f {
    let horizon = HORIZON * scene.size.y;
    let down = clamp(p.y / horizon, 0.0, 1.0);
    var color = mix(night_tone(), dusk_tone(), pow(down, 2.8));

    let cell = floor(p / 84.0);
    let star = (cell + 0.2 + 0.6 * vec2f(hash(cell), hash(cell + 7.0))) * 84.0;
    let twinkle = 0.55 + 0.45 * sway(4.0 + floor(3.0 * hash(cell + 3.0)), 40.0 * hash(cell));
    let bright = step(0.35, hash(cell + 11.0)) * (1.0 - smoothstep(0.35, 0.8, down));
    color += 0.30 * (1.0 - scene.light) * bright * twinkle * exp(-0.5 * dot(p - star, p - star) / 1.6);

    let drift = 90.0 * sway(900.0, 0.0);
    let streak = noise(vec2f((p.x + drift) / 210.0, p.y / 15.0 + 3.0 * noise(p / 190.0)));
    let low = smoothstep(0.45, 0.9, down);
    color = mix(color, cloud_tone(), 0.42 * low * smoothstep(0.5, 0.95, streak));

    let away = p - sun_center();
    let far = length(away * vec2f(0.8, 1.0));
    let breath = 1.0 + 0.07 * sway(10.0, 0.0);
    color += glow_tone() * (0.20 * exp(-far / 130.0) + 0.10 * exp(-far / 360.0));

    let r = length(away);
    color += glow_tone() * 0.34 * breath * exp(-max(r - SUN_RADIUS, 0.0) / 20.0);
    var light = mix(sun_high_tone(), sun_low_tone(), smoothstep(-SUN_RADIUS, 0.45 * SUN_RADIUS, away.y));
    light += glow_tone() * 0.10 * (1.0 - smoothstep(0.0, SUN_RADIUS, r));
    let veil = noise(vec2f((p.x + drift) / 90.0, p.y / 11.0));
    light = mix(light, cloud_tone(), 0.22 * low * smoothstep(0.45, 0.95, veil));
    return mix(color, light, inside(r - SUN_RADIUS, EDGE));
}

fn shore(x: f32) -> f32 {
    let u = x / scene.size.x;
    let bay = 0.715 - 0.045 * cos(u * 4.2 + 0.6);
    return bay * scene.size.y + 14.0 * (noise(vec2f(x / 120.0, 2.0)) - 0.5);
}

struct Wash {
    edge: f32,
    wet: f32,
    rush: f32,
}

fn wash(p: vec2f) -> Wash {
    let t = fract(cycle(9.0) + 0.45 * noise(vec2f(p.x / 340.0, 9.0)));
    let start = shore(p.x) - 12.0;
    var reach = 0.5 - 0.5 * cos(TAU * 0.5 * min(t / RISE, 1.0));
    if t > RISE {
        reach = 0.5 + 0.5 * cos(TAU * 0.5 * (t - RISE) / (1.0 - RISE));
    }
    let lace = 7.0 * (noise(vec2f(p.x / 26.0, 4.0)) + 0.6 * noise(vec2f(p.x / 11.0, 8.0)));
    let level = clamp((p.y - start - lace) / REACH, -1.0, 1.0);
    let ebb = acos(clamp(2.0 * level - 1.0, -1.0, 1.0)) / (TAU * 0.5);
    let arrived = RISE * (1.0 - ebb);
    let left = RISE + (1.0 - RISE) * ebb;
    var dry = max(t - left, 0.0);
    if t < arrived {
        dry = t + 1.0 - left;
    }
    let covered = 1.0 - smoothstep(0.82, 1.12, level);
    return Wash(start + lace + REACH * reach, covered * exp(-1.5 * dry), smoothstep(0.0, 0.2, t) * (1.0 - t));
}

fn sea(p: vec2f, edge: f32) -> vec3f {
    let horizon = HORIZON * scene.size.y;
    let near = clamp((p.y - horizon) / (edge - horizon), 0.0, 1.0);
    var color = mix(sea_far_tone(), sea_near_tone(), smoothstep(0.0, 0.75, near));
    color = mix(color, shallow_tone(), 0.8 * smoothstep(0.72, 1.0, near));

    let depth = 1.0 / (0.13 + near);
    let bend = 0.55 * noise(vec2f(p.x / (110.0 + 260.0 * near), 1.5 * depth));
    let phase = fract(0.85 * depth + bend + cycle(6.0));
    let crest = pow(0.5 + 0.5 * cos(TAU * phase), 7.0);
    color += vec3f(0.060, 0.070, 0.070) * crest * (0.35 + 0.65 * near);
    let slant = vec2f(p.x / 46.0 + 0.11 * p.y, p.y / 13.0 - 0.012 * p.x);
    let drift = vec2f(sway(12.0, 0.0), 2.0 * sway(10.0, 1.0));
    let broken = 0.6 * noise(slant + drift) + 0.4 * noise(2.3 * slant.yx + drift.yx);
    let breaker = crest * smoothstep(0.5, 0.85, near) * smoothstep(0.32, 0.72, broken);
    color = mix(color, foam_tone(), 0.38 * breaker);

    let across = (p.x - sun_center().x) / (46.0 + 120.0 * near);
    let ripple = noise(vec2f(p.x / 22.0 + 2.0 * sway(8.0, 0.0), 11.0 * depth + sway(10.0, 1.0)));
    let shimmer = noise(vec2f(p.x / 31.0 - 2.0 * sway(12.0, 2.0), 9.0 * depth - sway(9.0, 0.0)));
    let glitter = 0.5 * (ripple + shimmer);
    let lane = exp(-across * across) * (0.25 + 0.75 * smoothstep(0.45, 0.8, glitter));
    color += glow_tone() * 0.40 * lane * (1.0 - 0.85 * near);
    let haze = exp(-(p.y - horizon) / 10.0);
    return mix(color, dusk_tone(), 0.45 * haze);
}

fn sand(p: vec2f, water: Wash) -> vec3f {
    let top = shore(p.x);
    let deep = clamp((p.y - top) / (scene.size.y - top), 0.0, 1.0);
    var color = mix(sand_lit_tone(), sand_dim_tone(), pow(deep, 0.8));
    let ridges = sin(p.y / 7.0 + 5.0 * noise(vec2f(p.x / 150.0, p.y / 60.0)));
    color *= 1.0 + 0.035 * ridges * smoothstep(0.1, 0.4, deep);
    color *= 0.93 + 0.14 * noise(p / 46.0);
    color *= 0.97 + 0.06 * noise(p / 3.0);
    color += glow_tone() * 0.07 * exp(-abs(p.x - sun_center().x) / 330.0) * (1.0 - deep);

    let across = (p.x - sun_center().x) / 150.0;
    let shine = sand_wet_tone() + glow_tone() * 0.13 * exp(-across * across);
    return mix(color, shine, 0.85 * water.wet);
}

fn shoreline(p: vec2f) -> vec3f {
    let water = wash(p);
    let past = p.y - water.edge;
    var color = sand(p, water);
    let sheet = inside(past, EDGE);
    let thin = smoothstep(-46.0, 0.0, past);
    color = mix(color, mix(sea(p, water.edge), color, 0.55 * thin), sheet);
    let lace = noise(vec2f(p.x / 13.0, p.y / 8.0));
    let lip = smoothstep(-13.0, -2.0, past) * inside(past, EDGE);
    let trail = smoothstep(-34.0, -8.0, past) * sheet * smoothstep(0.55, 0.85, lace);
    let foam = lip * (0.35 + 0.65 * lace) + 0.40 * trail;
    return mix(color, foam_tone(), clamp(foam, 0.0, 1.0) * (0.34 + 0.34 * water.rush));
}

fn shadow(color: vec3f, p: vec2f, center: vec2f, half: vec2f) -> vec3f {
    let q = (p - center) / half;
    return color * (1.0 - mix(0.55, 0.26, scene.light) * exp(-1.6 * dot(q, q)));
}

fn towel(base: vec3f, q: vec2f, blur: f32) -> vec3f {
    let flat_q = vec2f(q.x - 62.0 + 1.1 * (q.y - 13.0), q.y - 13.0);
    let cloth = box(flat_q, vec2f(46.0, 9.5), 1.5);
    let stripe = abs(fract(flat_q.x / 15.0) - 0.5) * 15.0 - 3.4;
    var color = mix(cloth_cool_tone(), cloth_pale_tone(), inside(stripe, blur));
    color *= 0.88 + 0.12 * noise(q / 9.0);
    let lifted = mix(base * 0.72, base, smoothstep(0.0, 6.0, cloth));
    return mix(lifted, color, inside(cloth, blur));
}

fn ball(base: vec3f, q: vec2f, blur: f32) -> vec3f {
    let at = (q - vec2f(118.0, -4.0)) / 13.0;
    let round = length(at);
    let grounded = shadow(base, q, vec2f(110.0, 9.0), vec2f(20.0, 5.0));
    let seam = (atan2(at.y + 0.45, at.x + 0.30) / TAU + 0.5) * 6.0;
    let stripe = abs(fract(0.5 * seam) - 0.5) - 0.25;
    var color = mix(cloth_pale_tone(), cloth_warm_tone(), inside(stripe, 0.05));
    color = mix(color, cloth_pale_tone(), inside(length(at + vec2f(0.30, 0.45)) - 0.2, blur / 13.0));
    color *= 0.92 + 0.22 * dot(at, vec2f(0.7, -0.7));
    return mix(grounded, color, inside(round - 1.0, blur / 13.0));
}

fn canopy(base: vec3f, q: vec2f, blur: f32) -> vec3f {
    let wide = 72.0;
    let x = clamp(q.x / wide, -1.0, 1.0);
    let rim = 13.0 * sqrt(1.0 - x * x);
    let down = clamp((q.y + 41.0) / (41.0 + rim), 0.0, 1.0);
    let around = sqrt(max(1.0 - (1.0 - down) * (1.0 - down), 1e-4));
    let turn = asin(clamp(x / around, -1.0, 1.0)) / (0.25 * TAU);
    let panel = turn * 3.5 + 0.5;
    let scallop = 3.5 * abs(sin(0.5 * TAU * panel));

    let dome = (length(q / vec2f(wide, 41.0)) - 1.0) * 41.0;
    let skirt = max(abs(q.x) - wide, q.y - rim + 3.5 - scallop);
    let shape = select(skirt, dome, q.y < 0.0);
    let stripe = abs(fract(0.5 * panel) - 0.5) * 2.0 - 0.5;
    var color = mix(cloth_pale_tone(), cloth_warm_tone(), inside(stripe, 0.05));
    color *= 0.86 + 0.24 * turn - 0.10 * down;
    let rib = abs(fract(panel + 0.5) - 0.5);
    color *= 0.90 + 0.10 * smoothstep(0.0, 0.10, rib);
    return mix(base, color, inside(shape, blur));
}

fn umbrella(base: vec3f, p: vec2f, s: f32) -> vec3f {
    let ground = vec2f(0.135 * scene.size.x, 0.865 * scene.size.y);
    let q = (p - ground) / s;
    if q.x < -170.0 || q.x > 150.0 || q.y < -170.0 || q.y > 50.0 {
        return base;
    }
    let blur = EDGE / s;
    var color = shadow(base, q, vec2f(-62.0, 10.0), vec2f(78.0, 13.0));
    color = towel(color, q, blur);
    color = ball(color, q, blur);
    let leaning = turned(q, 0.15 + 0.012 * sway(6.0, 0.0));
    let pole = segment(leaning, vec2f(0.0), vec2f(0.0, -100.0)) - 1.9;
    let buried = inside(q.y - 2.0, 2.0);
    color = mix(color, pole_tone() * (0.9 + 0.15 * leaning.x), inside(pole, blur) * buried);
    color = canopy(color, leaning - vec2f(0.0, -96.0), blur);
    let tip = segment(leaning, vec2f(0.0, -136.0), vec2f(0.0, -142.0)) - 1.7;
    return mix(color, pole_tone(), inside(tip, blur));
}

fn turret(base: vec3f, q: vec2f, half: vec2f, blur: f32) -> vec3f {
    let at = q + vec2f(0.0, half.y);
    let flare = 1.0 + 0.10 * at.y / half.y;
    let body = box(vec2f(at.x / flare, at.y), half, 1.0);
    let crown = box(at + vec2f(0.0, half.y + 2.0), vec2f(half.x + 2.5, 5.0), 0.8);
    let gap = max(abs(abs(at.x) - 0.52 * half.x) - 0.17 * half.x, at.y + half.y + 2.5);
    let shape = min(body, max(crown, -gap));
    let lit = clamp(at.x / half.x, -1.0, 1.0);
    var color = sand_wall_tone() * (1.02 + 0.30 * lit) * (0.90 + 0.18 * noise(q / 4.0));
    color = mix(color, color * 0.72, inside(abs(at.y + half.y - 4.5) - 0.8, blur));
    return mix(base, color, inside(shape, blur));
}

fn castle(base: vec3f, p: vec2f, s: f32) -> vec3f {
    let ground = vec2f(0.845 * scene.size.x, 0.890 * scene.size.y);
    let q = (p - ground) / s;
    if abs(q.x) > 130.0 || q.y < -120.0 || q.y > 40.0 {
        return base;
    }
    let blur = EDGE / s;
    var color = shadow(base, q, vec2f(-16.0, 7.0), vec2f(74.0, 10.0));
    let mound = (length((q - vec2f(0.0, 3.0)) / vec2f(66.0, 13.0)) - 1.0) * 13.0;
    color = mix(color, sand_lit_tone() * (0.92 + 0.004 * q.x), inside(mound, 3.0));

    let mast = segment(q, vec2f(0.0, -66.0), vec2f(0.0, -96.0)) - 0.9;
    color = mix(color, pole_tone(), inside(mast, blur));
    let along = clamp((q.x - 1.0) / 21.0, 0.0, 1.0);
    let wave = 2.0 * along * sin(TAU * (cycle(2.0) - 0.8 * along));
    let pennant = max(abs(q.y + 88.5 - wave) - 7.0 * (1.0 - along), max(1.0 - q.x, q.x - 22.0));
    color = mix(color, crab_tone() * (0.90 + 0.10 * wave), inside(pennant, blur));

    color = turret(color, q - vec2f(0.0, 0.0), vec2f(15.0, 31.0), blur);
    color = turret(color, q - vec2f(0.0, 3.0), vec2f(36.0, 13.0), blur);
    color = turret(color, q - vec2f(-39.0, 5.0), vec2f(11.0, 22.0), blur);
    color = turret(color, q - vec2f(39.0, 5.0), vec2f(11.0, 22.0), blur);

    let arch = max(length(vec2f(q.x, min(q.y + 8.0, 0.0))) - 6.5, q.y - 3.0);
    var holes = arch;
    holes = min(holes, box(q - vec2f(0.0, -44.0), vec2f(2.4, 4.5), 2.0));
    holes = min(holes, box(q - vec2f(-39.0, -23.0), vec2f(2.0, 3.8), 1.8));
    holes = min(holes, box(q - vec2f(39.0, -23.0), vec2f(2.0, 3.8), 1.8));
    color = mix(color, sand_hole_tone(), inside(holes, blur));
    let drift = q.y - 6.0 + 4.0 * noise(vec2f(q.x / 11.0, 5.0));
    return mix(color, base, smoothstep(-2.0, 2.0, drift));
}

fn starfish(base: vec3f, p: vec2f, s: f32) -> vec3f {
    let at = vec2f(0.455 * scene.size.x, 0.950 * scene.size.y);
    let q = (p - at) / s;
    if abs(q.x) > 30.0 || abs(q.y) > 24.0 {
        return base;
    }
    let laid = turned(q / vec2f(1.0, 0.72), 0.35);
    let far = length(laid);
    let arm = 0.5 + 0.5 * cos(5.0 * atan2(laid.y, laid.x));
    let shape = far - 5.2 - 9.5 * pow(arm, 1.6);
    var color = shadow(base, q, vec2f(-2.0, 3.0), vec2f(17.0, 9.0));
    let skin = star_tone() * (1.10 - 0.022 * far) * (0.92 + 0.10 * pow(arm, 6.0));
    color = mix(color, skin, inside(shape, EDGE / s));
    return color;
}

fn shell(base: vec3f, p: vec2f, at: vec2f, s: f32, tilt: f32) -> vec3f {
    let q = turned((p - at) / s, tilt);
    if abs(q.x) > 24.0 || abs(q.y) > 24.0 {
        return base;
    }
    let hinge = q - vec2f(0.0, 6.0);
    let angle = atan2(hinge.x, -hinge.y);
    let ribs = 0.5 + 0.5 * cos(angle * 11.0);
    let fan = max(length(hinge) - 13.0 - 1.1 * ribs, (abs(angle) - 1.12) * 6.0);
    let shape = min(fan, box(hinge, vec2f(4.0, 1.8), 1.0));
    var color = shadow(base, q, vec2f(-1.0, 6.0), vec2f(14.0, 6.0));
    let pearl = cloth_pale_tone() * (0.80 + 0.20 * ribs) * (1.05 - 0.016 * length(hinge));
    color = mix(color, pearl, inside(shape, 0.8 * EDGE / s));
    return color;
}

fn washed_up(base: vec3f, p: vec2f, s: f32) -> vec3f {
    var color = starfish(base, p, s);
    let size = scene.size;
    color = shell(color, p, vec2f(0.695, 0.945) * size, 0.95 * s, 0.45);
    color = shell(color, p, vec2f(0.728, 0.962) * size, 0.62 * s, -0.55);
    return shell(color, p, vec2f(0.060, 0.955) * size, 0.80 * s, -0.30);
}

fn critter(base: vec3f, p: vec2f, at: vec2f, s: f32, step: f32, cheer: f32) -> vec3f {
    let q = (p - at) / s;
    if abs(q.x) > 40.0 || abs(q.y) > 40.0 {
        return base;
    }
    let blur = 0.7 * EDGE / s;
    var color = shadow(base, p, at + vec2f(0.0, 9.0) * s, vec2f(22.0, 5.0) * s);
    var limbs = 1e3;
    for (var i = 0; i < 6; i++) {
        let side = select(-1.0, 1.0, i > 2);
        let row = f32(i % 3);
        let lift = max(0.0, sin(step + 2.1 * row + 1.6 * side)) * 2.5;
        let hip = vec2f(side * (7.0 + 1.5 * row), 3.0);
        let foot = vec2f(side * (11.0 + 4.5 * row), 9.5 - lift);
        limbs = min(limbs, segment(q, hip, foot) - 1.1);
    }
    for (var side = -1.0; side < 2.0; side += 2.0) {
        let claw = vec2f(side * (16.0 + cheer), -5.0 - 9.0 * cheer);
        limbs = min(limbs, segment(q, vec2f(side * 10.0, 0.0), claw) - 1.3);
        let grip = max(length(q - claw) - 5.0, 1.6 - length(q - claw - vec2f(side * 1.0, -4.5)));
        limbs = min(limbs, grip);
    }
    color = mix(color, crab_tone() * 0.80, inside(limbs, blur));
    let shell = length(q / vec2f(1.0, 0.70)) - 12.0;
    color = mix(color, crab_tone() * (1.0 - 0.022 * q.y), inside(shell, blur));
    for (var side = -1.0; side < 2.0; side += 2.0) {
        let eye = length(q - vec2f(side * 4.0, -4.5));
        color = mix(color, foam_tone(), inside(eye - 2.7, blur));
        color = mix(color, PUPIL, inside(eye - 1.4, blur));
    }
    return color;
}

fn crabs(base: vec3f, p: vec2f, s: f32) -> vec3f {
    let t = cycle(48.0);
    let there = smoothstep(0.05, 0.42, t) - smoothstep(0.55, 0.92, t);
    let pace = step(0.05, t) * step(t, 0.42) + step(0.55, t) * step(t, 0.92);
    let first = 0.34 * scene.size.x;
    let last = 0.68 * scene.size.x;
    let walker = vec2f(mix(first, last, there), 0.868 * scene.size.y);
    let legs = TAU * there * (last - first) / (26.0 * s);
    let rest = (1.0 - pace) * (0.5 + 0.5 * sway(1.5, 0.0));

    var color = base;
    let print = vec2f(fract(p.x / (13.0 * s)) - 0.5, (p.y - walker.y) / (13.0 * s) - 0.72);
    let row = min(length(print), length(print - vec2f(0.0, 0.5)));
    let walked = smoothstep(first, first + 20.0, p.x) * inside(p.x - walker.x, 12.0);
    let age = exp(-abs(walker.x - p.x) / (190.0 * s));
    color *= 1.0 - 0.24 * walked * age * inside(row - 0.10, 0.10);
    color = critter(color, p, walker, 1.05 * s, legs, rest);

    let hello = smoothstep(0.80, 0.86, cycle(15.0)) - smoothstep(0.94, 1.0, cycle(15.0));
    let buddy = vec2f(0.225 * scene.size.x, 0.925 * scene.size.y);
    return critter(color, p, buddy, 0.85 * s, 0.6, hello * (0.6 + 0.4 * sway(1.0, 0.0)));
}

@fragment
fn beach(in: Corner) -> @location(0) vec4f {
    let p = in.at;
    let s = clamp(scene.size.y / 856.0, 0.62, 1.25);
    let horizon = HORIZON * scene.size.y;
    let below = smoothstep(-0.5 * EDGE, 0.5 * EDGE, p.y - horizon);
    var color = vec3f(0.0);
    if below < 1.0 {
        color = sky(p);
    }
    if below > 0.0 {
        color = mix(color, shoreline(p), below);
    }
    color = washed_up(color, p, s);
    color = castle(color, p, s);
    color = umbrella(color, p, s);
    color = crabs(color, p, s);
    let edge = 2.0 * p / scene.size - 1.0;
    color *= 1.0 - mix(0.22, 0.05, scene.light) * smoothstep(0.55, 1.5, dot(edge, edge));
    return vec4f(color, 1.0);
}

const TAPS = 16;
const FROST_TAPS = 40;
const GOLDEN = 2.3999632;

@fragment
fn soften(in: Corner) -> @location(0) vec4f {
    let frosted = in.at.x < 0.0;
    let away = 1.0 - scene.presence;
    let sharp = select(BLUR + FROST * away, FROST, frosted);
    let radius = mix(sharp, FROST, scene.hush);
    let taps = select(TAPS, FROST_TAPS, radius > BLUR);
    var sum = vec3f(0.0);
    var total = 0.0;
    for (var i = 0; i < taps; i++) {
        let reach = 2.0 * sqrt((f32(i) + 0.5) / f32(taps));
        let angle = f32(i) * GOLDEN;
        let at = in.at + scene.origin + radius * reach * vec2f(cos(angle), sin(angle));
        let weight = exp(-0.5 * reach * reach);
        sum += weight * textureSampleLevel(drawn, smooth_edges, at / scene.canvas, 0.0).rgb;
        total += weight;
    }
    return vec4f(sum / total, 1.0);
}

const DAWN = 0.7;

@fragment
fn unveil(in: Corner) -> @location(0) vec4f {
    let sun = vec2f(SUN_AT, HORIZON) * scene.size;
    let far = length(in.at - sun) / length(scene.canvas);
    let day = smoothstep(0.0, DAWN, scene.presence * (1.0 + DAWN) - far);
    let grain = (hash(in.clip.xy) - 0.5) / 255.0;
    let color = textureSampleLevel(drawn, smooth_edges, (in.at + scene.origin) / scene.canvas, 0.0).rgb;
    return vec4f(mix(night_tone(), color, day) + grain, 1.0);
}
