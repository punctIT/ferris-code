// Ferris, toon shading. Port direct al shader-elor din assets/mascot/ferris3d.js.
// Culorile sunt sRGB și rămân așa: egui amestecă și el în spațiul gamma, ca browser-ul.

struct Globals {
    vp: mat4x4<f32>,
    cam: vec4<f32>,
    up: vec4<f32>,
    // x: gura (0..1), y: câte umbre sunt
    misc: vec4<f32>,
    blobs: array<vec4<f32>, 12>,
};
@group(0) @binding(0) var<uniform> g: Globals;

struct Draw {
    model: mat4x4<f32>,
    n0: vec4<f32>,
    n1: vec4<f32>,
    n2: vec4<f32>,
    col: vec4<f32>,
    shade: vec4<f32>,
    // [mărimea reflexiei, tăria ei, lumina de contur, umbra de dedesubt]
    mat: vec4<f32>,
    // capsule: [raza de început, raza de capăt, lungimea, turtirea]
    limb: vec4<f32>,
    // x: e capsulă, y: îndoire, z: are gura, w: a doua reflexie (ochi)
    flags: vec4<f32>,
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
    if (d.flags.x > 0.5) {
        // capsula se întinde, se subțiază și se îndoaie aici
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

@fragment
fn fs_toon(i: VOut) -> @location(0) vec4<f32> {
    let N = normalize(i.wnrm);
    let V = normalize(g.cam.xyz - i.wpos);
    let L = normalize(vec3<f32>(-0.55, 0.9, 0.3));
    let ndl = dot(N, L);
    let col = d.col.xyz;

    // două trepte de lumină, ca la desene animate
    var c = mix(d.shade.xyz, col, smoothstep(-0.12, 0.22, ndl));
    c = mix(c, min(col * 1.16 + vec3<f32>(0.035), vec3<f32>(1.0)), smoothstep(0.6, 0.78, ndl) * 0.6);
    c = c * mix(1.0 - d.mat.w, 1.0, smoothstep(-0.8, 0.1, dot(N, g.up.xyz)));

    // gura: o jumătate de elipsă pe fața carapacei
    let y0 = 0.1;
    let mh = 0.02 + 0.055 * g.misc.x;
    let qx = i.opos.x / 0.085;
    let qy = (i.opos.y - y0) / mh;
    let e = qx * qx + qy * qy;
    let aa = fwidth(e) * 1.2 + 1e-4;
    var m = (1.0 - smoothstep(1.0 - aa, 1.0 + aa, e)) * smoothstep(-0.004, 0.004, y0 - i.opos.y);
    m = m * d.flags.z * step(0.3, i.opos.z);
    c = mix(c, vec3<f32>(0.25, 0.05, 0.0), m);

    // lumină caldă pe contur
    let fr = 1.0 - max(dot(N, V), 0.0);
    let rim = smoothstep(0.55, 0.8, fr) * smoothstep(-0.3, 0.3, dot(N, normalize(vec3<f32>(0.35, 0.5, -0.8))) + 0.25);
    c = c + vec3<f32>(1.0, 0.62, 0.35) * rim * d.mat.z;

    // reflexii tari (a doua doar pe ochi)
    let H = normalize(L + V);
    let s1 = smoothstep(1.0 - d.mat.x - 0.01, 1.0 - d.mat.x + 0.01, dot(N, H)) * d.mat.y;
    let H2 = normalize(normalize(vec3<f32>(0.6, -0.15, 0.8)) + V);
    let s2 = smoothstep(0.984, 0.991, dot(N, H2)) * d.flags.w;
    c = mix(c, vec3<f32>(1.0, 0.98, 0.95), clamp(s1 + s2, 0.0, 1.0));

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

// umbre moi pe sol: negru semi-transparent (alpha premultiplicat)
@fragment
fn fs_ground(i: GOut) -> @location(0) vec4<f32> {
    var sh = 0.0;
    let count = i32(g.misc.y);
    for (var k = 0; k < 12; k = k + 1) {
        if (k >= count) {
            break;
        }
        let b = g.blobs[k];
        let q = (i.xz - b.xy) / b.z;
        sh = 1.0 - (1.0 - sh) * (1.0 - b.w * exp(-dot(q, q) * 2.2));
    }
    return vec4<f32>(0.0, 0.0, 0.0, sh * 0.6);
}
