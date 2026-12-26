struct Scene {
    canvas: vec2f,
    origin: vec2f,
    size: vec2f,
    time: f32,
    presence: f32,
    light: f32,
    hush: f32,
    ground: vec4f,
    accent: vec4f,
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

const BLUR = 2.4;
const FROST = 12.0;

fn tone(dark: vec3f, light: vec3f) -> vec3f {
    return mix(dark, light, scene.light);
}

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
const DAWN_AT = vec2f(0.9, 0.5);

@fragment
fn unveil(in: Corner) -> @location(0) vec4f {
    let far = length(in.at - DAWN_AT * scene.size) / length(scene.canvas);
    let day = smoothstep(0.0, DAWN, scene.presence * (1.0 + DAWN) - far);
    let grain = (hash(in.clip.xy) - 0.5) / 255.0;
    let color = textureSampleLevel(drawn, smooth_edges, (in.at + scene.origin) / scene.canvas, 0.0).rgb;
    return vec4f(mix(scene.ground.rgb, color, day) + grain, 1.0);
}
