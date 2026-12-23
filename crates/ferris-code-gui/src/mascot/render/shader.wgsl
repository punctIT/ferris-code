struct Globals {
    vp: mat4x4<f32>,
    cam: vec4<f32>,
    up: vec4<f32>,
    misc: vec4<f32>,
    lamp: vec4<f32>,
    tint: vec4<f32>,
    blobs: array<vec4<f32>, 16>,
};
@group(0) @binding(0) var<uniform> g: Globals;

struct Draw {
    model: mat4x4<f32>,
    n0: vec4<f32>,
    n1: vec4<f32>,
    n2: vec4<f32>,
    col: vec4<f32>,
    shade: vec4<f32>,
    mat: vec4<f32>,
    limb: vec4<f32>,
    flags: vec4<f32>,
    extra: vec4<f32>,
};
@group(1) @binding(0) var<uniform> d: Draw;

struct VIn {
    @location(0) pos: vec3<f32>,
    @location(1) nrm: vec3<f32>,
    @location(2) t: f32,
};

struct VOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) wpos: vec3<f32>,
    @location(1) wnrm: vec3<f32>,
    @location(2) opos: vec3<f32>,
};

@vertex
fn vs_toon(v: VIn) -> VOut {
    var p = v.pos;
    var n = v.nrm;
    if (d.flags.x > 1.5) {
        p = v.pos * (d.limb.xyz - vec3<f32>(d.limb.w)) + v.nrm * d.limb.w;
    } else if (d.flags.x > 0.5) {
        let L = d.limb;
        let bend = d.flags.y;
        let r = mix(L.x, L.y, v.t);
        p = vec3<f32>(v.pos.x * r, v.t * L.z + v.pos.y * r, v.pos.z * r * L.w);
        p.x = p.x + bend * L.z * v.t * v.t;
        let slope = -(L.y - L.x) / max(L.z, 1e-4) * (1.0 - abs(v.pos.y));
        n = normalize(vec3<f32>(v.pos.x, v.pos.y + slope, v.pos.z / L.w));
        n = normalize(vec3<f32>(n.x, n.y - 2.0 * bend * v.t * n.x, n.z));
    }
    let w = d.model * vec4<f32>(p, 1.0);
    let nm = mat3x3<f32>(d.n0.xyz, d.n1.xyz, d.n2.xyz);
    var o: VOut;
    o.clip = g.vp * w;
    o.wpos = w.xyz;
    o.wnrm = nm * n;
    o.opos = p;
    return o;
}

struct Ink {
    col: vec3<f32>,
    amount: f32,
    glow: f32,
};

fn hash(n: f32) -> f32 {
    return fract(sin(n * 127.1 + 311.7) * 43758.5453);
}

fn disc(r: f32, radius: f32, px: f32) -> f32 {
    return 1.0 - smoothstep(radius - px, radius + px, r);
}

fn gear_mark(p: vec2<f32>, px: f32) -> f32 {
    let r = length(p);
    let teeth = smoothstep(-0.3, 0.3, cos(atan2(p.y, p.x) * 8.0));
    let ring = disc(r, 0.4 + 0.1 * teeth, px) * (1.0 - disc(r, 0.25, px));
    return max(ring, disc(r, 0.12, px));
}

fn question_mark(p: vec2<f32>, px: f32) -> f32 {
    let c = p - vec2<f32>(0.0, 0.26);
    var arc = abs(length(c) - 0.27);
    if (c.x < 0.0 && c.y < 0.0) {
        arc = min(length(c - vec2<f32>(-0.27, 0.0)), length(c - vec2<f32>(0.0, -0.27)));
    }
    let s = p - vec2<f32>(0.0, clamp(p.y, -0.2, 0.0));
    let stroke = disc(min(arc, length(s)), 0.09, px);
    return max(stroke, disc(length(p - vec2<f32>(0.0, -0.5)), 0.11, px));
}

fn code_lines(uv: vec2<f32>) -> Ink {
    let rows = 7.0;
    let y = uv.y * rows + d.extra.y * 1.5;
    let row = floor(y);
    let v = abs(fract(y) - 0.5);
    let indent = floor(hash(row) * 3.0) * 0.1;
    let first = indent + 0.12 + 0.2 * hash(row + 0.3);
    let second = first + 0.06 + 0.35 * hash(row + 0.7);
    let on = step(v, 0.2);
    let a = on * step(0.08 + indent, uv.x) * step(uv.x, first + 0.08);
    let b = on * step(first + 0.13, uv.x) * step(uv.x, second + 0.13);
    let back = vec3<f32>(0.07, 0.09, 0.14);
    let warm = vec3<f32>(1.0, 0.6, 0.35);
    let cool = mix(vec3<f32>(0.45, 0.8, 1.0), vec3<f32>(0.55, 0.92, 0.65), step(0.5, hash(row + 0.9)));
    return Ink(mix(mix(back, warm, a), cool, b), 1.0, 1.0);
}

fn planks(p: vec3<f32>, ext: vec3<f32>, px: f32) -> f32 {
    let q = abs(p) / ext;
    var uv = p.xy / ext.xy;
    if (q.x > q.y && q.x > q.z) {
        uv = p.zy / ext.zy;
    } else if (q.y > q.z) {
        uv = p.xz / ext.xz;
    }
    let w = 0.045;
    let e = px / ext.x;
    let edge = max(abs(uv.x), abs(uv.y));
    let frame = 1.0 - smoothstep(w, w + e, abs(edge - 0.72));
    let inside = 1.0 - smoothstep(0.7, 0.7 + e, edge);
    let brace = 1.0 - smoothstep(w, w + e, abs(abs(uv.x - uv.y) - 0.26) * 0.7);
    let seam = 1.0 - smoothstep(w * 0.7, w * 0.7 + e, abs(abs(uv.y) - 0.36));
    let between = smoothstep(0.26, 0.26 + e, abs(uv.x - uv.y));
    return max(frame, inside * max(brace, seam * between * 0.7));
}

fn ink_at(p: vec3<f32>, px: f32) -> Ink {
    let ext = d.limb.xyz;
    let kind = d.flags.z;
    var ink = Ink(vec3<f32>(0.0), 0.0, 0.0);
    if (kind < 0.5) {
        return ink;
    } else if (kind < 1.5) {
        let y0 = 0.1;
        let q = vec2<f32>(p.x / 0.085, (p.y - y0) / (0.02 + 0.055 * g.misc.x));
        let aa = px * 26.0;
        let m = disc(length(q), 1.0, aa) * smoothstep(-0.004, 0.004, y0 - p.y) * step(0.3, p.z);
        return Ink(vec3<f32>(0.25, 0.05, 0.0), m, 0.0);
    } else if (kind < 2.5) {
        if (p.z > 0.0) {
            let m = gear_mark(p.xy / (ext.y * 0.75), px / (ext.y * 0.75));
            return Ink(vec3<f32>(1.0, 0.95, 0.88), m, 1.0);
        }
        let uv = vec2<f32>(0.5 - p.x / (ext.x * 1.84), 0.5 - p.y / (ext.y * 1.8));
        if (min(uv.x, uv.y) > 0.0 && max(uv.x, uv.y) < 1.0) {
            return code_lines(uv);
        }
        return Ink(vec3<f32>(0.08, 0.08, 0.1), 1.0, 0.0);
    } else if (kind < 3.5) {
        let m = gear_mark(p.xy / (ext.x * 0.95), px / (ext.x * 0.95));
        return Ink(vec3<f32>(1.0, 0.95, 0.86), m * step(0.0, p.z), 0.4);
    } else if (kind < 4.5) {
        return Ink(vec3<f32>(0.48, 0.29, 0.12), planks(p, ext, px) * 0.8, 0.0);
    } else if (kind < 5.5) {
        let s = ext.y * 1.15;
        let m = question_mark(p.xy / s, px / s) * step(0.0, p.z);
        return Ink(vec3<f32>(0.16, 0.14, 0.13), m, 0.0);
    }
    let a = fract((atan2(p.z, p.x) / 6.2831853 + p.y * 1.4) * 5.0);
    return Ink(vec3<f32>(1.0, 0.93, 0.85), step(0.5, a), 0.0);
}

@fragment
fn fs_toon(i: VOut) -> @location(0) vec4<f32> {
    let N = normalize(i.wnrm);
    let V = normalize(g.cam.xyz - i.wpos);
    let L = normalize(vec3<f32>(-0.55, 0.9, 0.3));
    let ndl = dot(N, L);
    let w = fwidth(i.opos);
    let ink = ink_at(i.opos, max(max(w.x, w.y), w.z) * 0.8 + 1e-4);
    let col = d.col.xyz;

    var c = mix(d.shade.xyz, col, smoothstep(-0.12, 0.22, ndl));
    c = mix(c, min(col * 1.16 + vec3<f32>(0.035), vec3<f32>(1.0)), smoothstep(0.6, 0.78, ndl) * 0.6);
    c = c * mix(1.0 - d.mat.w, 1.0, smoothstep(-0.8, 0.1, dot(N, g.up.xyz)));
    c = mix(c, ink.col, ink.amount);

    let to_lamp = g.lamp.xyz - i.wpos;
    let facing = smoothstep(-0.1, 0.75, dot(N, normalize(to_lamp + vec3<f32>(0.0, 1e-4, 0.0))));
    c = c + g.tint.xyz * g.lamp.w * facing / (1.0 + 2.2 * dot(to_lamp, to_lamp));

    let fr = 1.0 - max(dot(N, V), 0.0);
    let rim = smoothstep(0.55, 0.8, fr) * smoothstep(-0.3, 0.3, dot(N, normalize(vec3<f32>(0.35, 0.5, -0.8))) + 0.25);
    c = c + vec3<f32>(1.0, 0.62, 0.35) * rim * d.mat.z;

    let H = normalize(L + V);
    let s1 = smoothstep(1.0 - d.mat.x - 0.01, 1.0 - d.mat.x + 0.01, dot(N, H)) * d.mat.y;
    let H2 = normalize(normalize(vec3<f32>(0.6, -0.15, 0.8)) + V);
    let s2 = smoothstep(0.984, 0.991, dot(N, H2)) * d.flags.w;
    c = mix(c, vec3<f32>(1.0, 0.98, 0.95), clamp(s1 + s2, 0.0, 1.0));

    let own = mix(col, ink.col, ink.amount);
    c = mix(c, own, clamp(max(d.extra.x, ink.glow * ink.amount), 0.0, 1.0));
    return vec4<f32>(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}

struct GOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) xz: vec2<f32>,
};

@vertex
fn vs_ground(v: VIn) -> GOut {
    var o: GOut;
    o.xz = v.pos.xz;
    o.clip = g.vp * vec4<f32>(v.pos, 1.0);
    return o;
}

@fragment
fn fs_ground(i: GOut) -> @location(0) vec4<f32> {
    var sh = 0.0;
    let count = i32(g.misc.y);
    for (var k = 0; k < 16; k = k + 1) {
        if (k >= count) {
            break;
        }
        let b = g.blobs[k];
        let q = (i.xz - b.xy) / b.z;
        sh = 1.0 - (1.0 - sh) * (1.0 - b.w * exp(-dot(q, q) * 2.2));
    }
    return vec4<f32>(0.0, 0.0, 0.0, sh * 0.6);
}
