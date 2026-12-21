/*
 * rust-code mascot: Ferris the crab as a 3D cartoon.
 * Plain WebGL2, no libraries. Every mesh is generated in code and posed each frame,
 * so the same model, toon shading and animations can be ported to egui (wgpu) later.
 * One shared GL context per page draws every mascot canvas.
 *
 * Use: RcFerris.attach(canvas, { state }) -> { set({ state }), detach() }
 * The canvas is the "stage": the crab's box (2:1) plus MARGIN on each side.
 */
(function () {
  'use strict';
  if (window.RcFerris) return;

  const TAU = Math.PI * 2;
  const MARGIN = { x: 0.15, top: 1.1, bot: 0.15 }; // stage around the box: x in box widths, top/bot in box heights
  const STATES = ['idle', 'thinking', 'working', 'waiting', 'done', 'sleeping'];

  // ---------- math ----------
  const clamp = (x, a, b) => Math.min(b, Math.max(a, x));
  const mix = (a, b, t) => a + (b - a) * t;
  const sstep = (a, b, x) => { const t = clamp((x - a) / (b - a), 0, 1); return t * t * (3 - 2 * t); };
  const frac = (x) => x - Math.floor(x);
  const hash1 = (n) => frac(Math.sin(n * 127.1 + 311.7) * 43758.5453);
  const vnoise = (x) => { const i = Math.floor(x), f = x - i, u = f * f * (3 - 2 * f); return mix(hash1(i), hash1(i + 1), u); };
  const wander = (t, s) => vnoise(t + s * 17.31) * 2 - 1;
  const bump = (x, a, b) => (x > a && x < b ? Math.sin(((x - a) / (b - a)) * Math.PI) : 0);

  const add = (a, b) => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
  const sub = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
  const scl = (a, s) => [a[0] * s, a[1] * s, a[2] * s];
  const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
  const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
  const len = (a) => Math.hypot(a[0], a[1], a[2]);
  const nrm = (a) => { const l = len(a) || 1; return [a[0] / l, a[1] / l, a[2] / l]; };
  const lerp3 = (a, b, t) => [mix(a[0], b[0], t), mix(a[1], b[1], t), mix(a[2], b[2], t)];
  const rotAxis = (v, k, a) => {
    const c = Math.cos(a), s = Math.sin(a), kv = cross(k, v), kd = dot(k, v) * (1 - c);
    return [v[0] * c + kv[0] * s + k[0] * kd, v[1] * c + kv[1] * s + k[1] * kd, v[2] * c + kv[2] * s + k[2] * kd];
  };

  // column-major 4x4
  const m4 = () => { const m = new Float32Array(16); m[0] = m[5] = m[10] = m[15] = 1; return m; };
  const m4mul = (a, b) => {
    const o = new Float32Array(16);
    for (let c = 0; c < 4; c++) for (let r = 0; r < 4; r++) {
      o[c * 4 + r] = a[r] * b[c * 4] + a[4 + r] * b[c * 4 + 1] + a[8 + r] * b[c * 4 + 2] + a[12 + r] * b[c * 4 + 3];
    }
    return o;
  };
  const m4basis = (X, Y, Z, O) => new Float32Array([X[0], X[1], X[2], 0, Y[0], Y[1], Y[2], 0, Z[0], Z[1], Z[2], 0, O[0], O[1], O[2], 1]);
  const m4pt = (m, p) => [
    m[0] * p[0] + m[4] * p[1] + m[8] * p[2] + m[12],
    m[1] * p[0] + m[5] * p[1] + m[9] * p[2] + m[13],
    m[2] * p[0] + m[6] * p[1] + m[10] * p[2] + m[14]
  ];
  const m4dir = (m, d) => [
    m[0] * d[0] + m[4] * d[1] + m[8] * d[2],
    m[1] * d[0] + m[5] * d[1] + m[9] * d[2],
    m[2] * d[0] + m[6] * d[1] + m[10] * d[2]
  ];
  const m4tr = (x, y, z) => { const m = m4(); m[12] = x; m[13] = y; m[14] = z; return m; };
  const m4sc = (x, y, z) => { const m = m4(); m[0] = x; m[5] = y; m[10] = z; return m; };
  const m4rotX = (a) => { const c = Math.cos(a), s = Math.sin(a), m = m4(); m[5] = c; m[6] = s; m[9] = -s; m[10] = c; return m; };
  const m4rotY = (a) => { const c = Math.cos(a), s = Math.sin(a), m = m4(); m[0] = c; m[2] = -s; m[8] = s; m[10] = c; return m; };
  const m4rotZ = (a) => { const c = Math.cos(a), s = Math.sin(a), m = m4(); m[0] = c; m[1] = s; m[4] = -s; m[5] = c; return m; };
  const nmat = (m) => {
    const a = [m[0], m[1], m[2]], b = [m[4], m[5], m[6]], c = [m[8], m[9], m[10]];
    const x = cross(b, c), y = cross(c, a), z = cross(a, b), det = dot(a, x) || 1;
    return new Float32Array([x[0] / det, x[1] / det, x[2] / det, y[0] / det, y[1] / det, y[2] / det, z[0] / det, z[1] / det, z[2] / det]);
  };
  const lookAt = (e, t, up) => {
    const z = nrm(sub(e, t)), x = nrm(cross(up, z)), y = cross(z, x);
    return new Float32Array([x[0], y[0], z[0], 0, x[1], y[1], z[1], 0, x[2], y[2], z[2], 0, -dot(x, e), -dot(y, e), -dot(z, e), 1]);
  };
  const frustum = (l, r, b, t, n, f) => {
    const m = new Float32Array(16);
    m[0] = (2 * n) / (r - l); m[5] = (2 * n) / (t - b); m[8] = (r + l) / (r - l); m[9] = (t + b) / (t - b);
    m[10] = -(f + n) / (f - n); m[11] = -1; m[14] = (-2 * f * n) / (f - n);
    return m;
  };

  // ---------- shaders: toon look ----------
  const VS = `#version 300 es
layout(location=0) in vec3 a_pos;
layout(location=1) in vec3 a_nrm;
layout(location=2) in float a_t;
uniform mat4 u_vp;
uniform mat4 u_model;
uniform mat3 u_nmat;
uniform int u_kind;
uniform vec4 u_limb;
uniform float u_bend;
out vec3 v_wpos;
out vec3 v_wnrm;
out vec3 v_opos;
out float v_t;
void main() {
  vec3 p = a_pos;
  vec3 n = a_nrm;
  if (u_kind == 1) {
    float r = mix(u_limb.x, u_limb.y, a_t);
    p = vec3(a_pos.x * r, a_t * u_limb.z + a_pos.y * r, a_pos.z * r * u_limb.w);
    p.x += u_bend * u_limb.z * a_t * a_t;
    float slope = -(u_limb.y - u_limb.x) / max(u_limb.z, 1e-4) * (1.0 - abs(a_pos.y));
    n = normalize(vec3(a_pos.x, a_pos.y + slope, a_pos.z / u_limb.w));
    n = normalize(vec3(n.x, n.y - 2.0 * u_bend * a_t * n.x, n.z));
  }
  vec4 w = u_model * vec4(p, 1.0);
  v_wpos = w.xyz;
  v_wnrm = u_nmat * n;
  v_opos = p;
  v_t = a_t;
  gl_Position = u_vp * w;
}`;

  // colours are sRGB on purpose: the lit side is exactly Ferris orange
  const FS = `#version 300 es
precision highp float;
in vec3 v_wpos;
in vec3 v_wnrm;
in vec3 v_opos;
in float v_t;
uniform vec3 u_cam;
uniform vec3 u_up;
uniform vec3 u_col;
uniform vec3 u_shade;
uniform vec4 u_mat;
uniform float u_spec2;
uniform int u_decal;
uniform float u_mouth;
out vec4 o;
void main() {
  vec3 N = normalize(v_wnrm);
  vec3 V = normalize(u_cam - v_wpos);
  vec3 L = normalize(vec3(-0.55, 0.9, 0.3));
  float ndl = dot(N, L);
  vec3 c = mix(u_shade, u_col, smoothstep(-0.12, 0.22, ndl));
  c = mix(c, min(u_col * 1.16 + 0.035, vec3(1.0)), smoothstep(0.6, 0.78, ndl) * 0.6);
  c *= mix(1.0 - u_mat.w, 1.0, smoothstep(-0.8, 0.1, dot(N, u_up)));
  if (u_decal == 1 && v_opos.z > 0.3) {
    float y0 = 0.1, w = 0.085, h = 0.02 + 0.055 * u_mouth;
    float e = pow(v_opos.x / w, 2.0) + pow((v_opos.y - y0) / h, 2.0);
    float aa = fwidth(e) * 1.2 + 1e-4;
    float m = (1.0 - smoothstep(1.0 - aa, 1.0 + aa, e)) * smoothstep(-0.004, 0.004, y0 - v_opos.y);
    c = mix(c, vec3(0.25, 0.05, 0.0), m);
  }
  float fr = 1.0 - max(dot(N, V), 0.0);
  float rim = smoothstep(0.55, 0.8, fr) * smoothstep(-0.3, 0.3, dot(N, normalize(vec3(0.35, 0.5, -0.8))) + 0.25);
  c += vec3(1.0, 0.62, 0.35) * rim * u_mat.z;
  vec3 H = normalize(L + V);
  float s1 = smoothstep(1.0 - u_mat.x - 0.01, 1.0 - u_mat.x + 0.01, dot(N, H)) * u_mat.y;
  vec3 H2 = normalize(normalize(vec3(0.6, -0.15, 0.8)) + V);
  float s2 = smoothstep(0.984, 0.991, dot(N, H2)) * u_spec2;
  c = mix(c, vec3(1.0, 0.98, 0.95), clamp(s1 + s2, 0.0, 1.0));
  o = vec4(c, 1.0);
}`;

  const GVS = `#version 300 es
layout(location=0) in vec3 a_pos;
uniform mat4 u_vp;
out vec2 v_xz;
void main() { v_xz = a_pos.xz; gl_Position = u_vp * vec4(a_pos, 1.0); }`;

  const GFS = `#version 300 es
precision highp float;
in vec2 v_xz;
uniform vec4 u_blob[12];
uniform int u_nb;
out vec4 o;
void main() {
  float sh = 0.0;
  for (int i = 0; i < 12; i++) {
    if (i >= u_nb) break;
    vec4 b = u_blob[i];
    vec2 d = (v_xz - b.xy) / b.z;
    sh = 1.0 - (1.0 - sh) * (1.0 - b.w * exp(-dot(d, d) * 2.2));
  }
  o = vec4(0.0, 0.0, 0.0, sh * 0.6);
}`;

  // ---------- meshes ----------
  function meshSphere(nu, nv) {
    const P = [], N = [], T = [], I = [];
    for (let j = 0; j <= nv; j++) {
      const ph = -Math.PI / 2 + (Math.PI * j) / nv, cp = Math.cos(ph), sp = Math.sin(ph);
      for (let i = 0; i <= nu; i++) {
        const th = (TAU * i) / nu, p = [Math.sin(th) * cp, sp, Math.cos(th) * cp];
        P.push(p[0], p[1], p[2]); N.push(p[0], p[1], p[2]); T.push(0);
      }
    }
    for (let j = 0; j < nv; j++) for (let i = 0; i < nu; i++) {
      const a = j * (nu + 1) + i, b = a + nu + 1;
      I.push(a, b, a + 1, a + 1, b, b + 1);
    }
    return { P, N, T, I };
  }

  // unit capsule along +Y: a_pos.xz = ring direction * cos(cap angle), a_pos.y = cap offset (in radii), a_t = 0..1 along the length
  function meshCapsule(nr, ny, nc) {
    const P = [], N = [], T = [], I = [], rings = [];
    for (let k = nc; k >= 1; k--) { const ph = (k / nc) * (Math.PI / 2); rings.push([0, -Math.sin(ph), Math.cos(ph)]); }
    for (let k = 0; k <= ny; k++) rings.push([k / ny, 0, 1]);
    for (let k = 1; k <= nc; k++) { const ph = (k / nc) * (Math.PI / 2); rings.push([1, Math.sin(ph), Math.cos(ph)]); }
    for (const [t, y, r] of rings) {
      for (let i = 0; i <= nr; i++) {
        const th = (TAU * i) / nr;
        P.push(Math.cos(th) * r, y, Math.sin(th) * r); N.push(0, 0, 0); T.push(t);
      }
    }
    for (let j = 0; j < rings.length - 1; j++) for (let i = 0; i < nr; i++) {
      const a = j * (nr + 1) + i, b = a + nr + 1;
      I.push(a, b, a + 1, a + 1, b, b + 1);
    }
    return { P, N, T, I };
  }

  // the shell: a dome with a crown of spikes on the sides, back and top; the face stays smooth
  const SPIKE_A = 0.2, SPIKE_H = 0.26;
  const SPIKES = (() => {
    const list = [];
    const ring = (ph, n, off, keepFace) => {
      for (let i = 0; i < n; i++) {
        const th = off + (TAU * i) / n;
        if (Math.abs(Math.atan2(Math.sin(th), Math.cos(th))) < keepFace) continue;
        list.push([Math.sin(th) * Math.cos(ph), Math.sin(ph), Math.cos(th) * Math.cos(ph)]);
      }
    };
    ring(0.3, 18, 0, 0.75);
    ring(0.78, 14, TAU / 28, 0.95);
    ring(1.22, 6, 0, 1.6);
    return list;
  })();
  const SPIKE_C = Math.cos(SPIKE_A);

  function shellPoint(th, ph) {
    const cp = Math.cos(ph), sp = Math.sin(ph);
    const n = [Math.sin(th) * cp, sp, Math.cos(th) * cp];
    let d = 0;
    for (const s of SPIKES) {
      const c = dot(n, s);
      if (c > SPIKE_C) d = Math.max(d, Math.pow(1 - Math.acos(Math.min(1, c)) / SPIKE_A, 1.4));
    }
    let x, y, z;
    if (sp >= 0) { x = Math.sin(th) * cp; z = Math.cos(th) * cp * 0.8; y = sp * 0.66; }
    else { const hf = Math.pow(Math.max(cp, 0), 0.35); x = Math.sin(th) * hf; z = Math.cos(th) * hf * 0.8; y = sp * 0.16; }
    const g = 1 + SPIKE_H * d;
    return [x * g, y * g, z * g];
  }

  function meshShell() {
    const nu = 240, nv = 110, rows = [], P = [], I = [];
    for (let j = 1; j < nv; j++) { const s = -1 + (2 * j) / nv; rows.push((Math.PI / 2) * s); }
    P.push(...shellPoint(0, -Math.PI / 2));
    for (const ph of rows) for (let i = 0; i < nu; i++) P.push(...shellPoint(-Math.PI + (TAU * i) / nu, ph));
    P.push(...shellPoint(0, Math.PI / 2));
    const top = 1 + rows.length * nu, last = 1 + (rows.length - 1) * nu;
    for (let i = 0; i < nu; i++) I.push(0, 1 + ((i + 1) % nu), 1 + i);
    for (let j = 0; j < rows.length - 1; j++) for (let i = 0; i < nu; i++) {
      const a = 1 + j * nu + i, b = 1 + j * nu + ((i + 1) % nu), c = a + nu, d = b + nu;
      I.push(a, b, c, b, d, c);
    }
    for (let i = 0; i < nu; i++) I.push(last + i, last + ((i + 1) % nu), top);
    const N = new Array(P.length).fill(0);
    let vol = 0;
    for (let k = 0; k < I.length; k += 3) {
      const ia = I[k] * 3, ib = I[k + 1] * 3, ic = I[k + 2] * 3;
      const a = [P[ia], P[ia + 1], P[ia + 2]], b = [P[ib], P[ib + 1], P[ib + 2]], c = [P[ic], P[ic + 1], P[ic + 2]];
      const n = cross(sub(b, a), sub(c, a));
      vol += dot(a, cross(b, c));
      for (const i of [ia, ib, ic]) { N[i] += n[0]; N[i + 1] += n[1]; N[i + 2] += n[2]; }
    }
    const sg = vol < 0 ? -1 : 1;
    for (let i = 0; i < N.length; i += 3) {
      const n = nrm([N[i], N[i + 1], N[i + 2]]);
      N[i] = n[0] * sg; N[i + 1] = n[1] * sg; N[i + 2] = n[2] * sg;
    }
    return { P, N, T: new Array(P.length / 3).fill(0), I };
  }

  // ---------- materials ----------
  const rgb = (hex) => { const n = parseInt(hex.slice(1), 16); return [((n >> 16) & 255) / 255, ((n >> 8) & 255) / 255, (n & 255) / 255]; };
  // m = [highlight size, highlight strength, rim light, darkening underneath]
  const MAT = {
    shell: { col: rgb('#F74C00'), shade: rgb('#B8320A'), m: [0.014, 0.8, 0.45, 0.35], spec2: 0, decal: 1 },
    claw: { col: rgb('#F74C00'), shade: rgb('#B8320A'), m: [0.016, 0.75, 0.45, 0.3], spec2: 0, decal: 0 },
    leg: { col: rgb('#E04300'), shade: rgb('#9C2806'), m: [0.012, 0.45, 0.3, 0.25], spec2: 0, decal: 0 },
    eye: { col: rgb('#161111'), shade: rgb('#070505'), m: [0.06, 1.0, 0.2, 0.0], spec2: 1, decal: 0 }
  };

  // ---------- rig ----------
  const UP = [0, 1, 0];
  const REST_H = 0.42;      // body centre above the ground
  const FOOT_R = 1.05;      // how far the feet stand from the centre
  const LEGS = [            // hip (for the +x side) and foot angle from straight ahead
    { hip: [0.55, -0.1, 0.25], a: 1.05 },
    { hip: [0.62, -0.1, 0.0], a: 1.5 },
    { hip: [0.52, -0.1, -0.25], a: 1.95 }
  ];
  const ARM = { anchor: [0.86, 0.02, 0.22], a: 0.32, b: 0.28 };
  const CAM = { eye: [0, 1.25, 4.3], target: [0, 0.66, 0], fov: (22 * Math.PI) / 180 };

  const clawRest = (s) => ({ w: [s * 1.2, 0.4, 0.35], d: nrm([s * 0.12, 1, 0.2]), open: 0.55, roll: 0 });
  function basePose() {
    return {
      body: { x: 0, y: 0, z: 0, yaw: -0.28, pitch: 0, roll: 0, sq: 1 },
      claw: [clawRest(-1), clawRest(1)],
      eye: [{ yaw: 0, pitch: 0, open: 1 }, { yaw: 0, pitch: 0, open: 1 }],
      gait: null, spread: 1, air: 0, tap: [0, 0, 0, 0, 0, 0], mouth: 0.5, fx: null
    };
  }

  const POSES = {
    idle(t, P) {
      const cyc = t % 12;
      const turn = sstep(7.0, 9.4, cyc);
      P.body.yaw = -0.28 + 0.2 * Math.sin(t * 0.45) + turn * TAU;
      if (cyc > 6.8 && cyc < 9.6) P.gait = { phase: t * 2.6, amp: 0.08, dir: 'turn', sign: 1, lift: 0.08 };
      P.body.y = 0.016 * Math.sin(t * 2.0);
      P.body.sq = 1 + 0.012 * Math.sin(t * 2.0);
      const k = Math.floor(t / 1.8), f = sstep(0, 0.12, frac(t / 1.8));
      for (let e = 0; e < 2; e++) {
        const E = P.eye[e];
        E.yaw = mix(hash1(k - 1), hash1(k), f) * 2 - 1;
        E.pitch = (mix(hash1((k - 1) * 1.7), hash1(k * 1.7), f) * 2 - 1) * 0.6;
        E.open = 1 - 0.92 * bump(frac(t / 4.6), 0, 0.045);
      }
      const wv = sstep(3.0, 3.4, cyc) * (1 - sstep(4.9, 5.3, cyc));
      if (wv > 0) {
        const c = P.claw[0];
        c.w = lerp3(c.w, [-1.1, 0.56, 0.42], wv);
        c.d = nrm(lerp3(c.d, [0.55 * Math.sin(t * TAU * 1.6), 1, 0.25], wv));
      }
      P.claw[1].open = 0.55 - 0.5 * (bump(cyc, 1.0, 1.3) + bump(cyc, 1.4, 1.7));
      P.claw[0].open = 0.55 - 0.5 * (bump(cyc, 10.5, 10.8) + bump(cyc, 10.9, 11.2));
      for (let c = 0; c < 2; c++) P.claw[c].w = add(P.claw[c].w, [0, 0.02 * Math.sin(t * 2.0 + c), 0]);
      P.tap[3] = 0.08 * (bump(cyc, 10.0, 10.3) + bump(cyc, 10.4, 10.7));
      P.mouth = 0.5;
    },
    thinking(t, P) {
      P.body.yaw = -0.42 + 0.08 * Math.sin(t * 0.6);
      P.body.roll = 0.06 * Math.sin(t * 0.8);
      P.body.y = 0.01 * Math.sin(t * 1.6);
      const tap = Math.max(0, Math.sin(t * TAU * 1.6));
      const C = P.claw[1];
      C.w = [0.9, 0.45 + 0.03 * tap, 0.15]; C.d = nrm([-0.7, 0.6, -0.1]); C.open = 0.15 + 0.4 * tap;
      const L = P.claw[0];
      L.w = [-1.12, 0.22, 0.42]; L.d = nrm([0.25, 1, 0.45]); L.open = 0.35 + 0.08 * Math.sin(t * 1.3);
      P.eye.forEach((E, e) => { E.pitch = -0.8 + 0.1 * wander(t * 0.5, e + 3); E.yaw = 0.6 + 0.3 * wander(t * 0.4, e + 7); });
      P.tap[0] = 0.07 * Math.max(0, Math.sin(t * TAU * 1.9));
      P.mouth = 0.12;
      P.fx = { type: 'think' };
    },
    working(t, P) {
      const vx = Math.cos(t * 1.1);
      P.body.x = 0.18 * Math.sin(t * 1.1);
      P.body.yaw = -0.2 + 0.05 * Math.sin(t * 0.7);
      P.gait = { phase: t * 2.8, amp: 0.07 * Math.abs(vx), dir: 'side', sign: vx >= 0 ? 1 : -1, lift: 0.07 };
      const impacts = [];
      let dip = 0;
      for (let c = 0; c < 2; c++) {
        const s = c ? 1 : -1, C = P.claw[c];
        const u = t * 1.7 + c * 0.5, ph = frac(u);
        let k;
        if (ph < 0.6) k = sstep(0, 0.6, ph);
        else if (ph < 0.72) { const q = (ph - 0.6) / 0.12; k = 1 - q * q; } else k = 0;
        C.w = lerp3([s * 0.75, 0.0, 0.75], [s * 0.95, 0.5, 0.5], k);
        C.d = nrm(lerp3([-s * 0.1, -0.7, 0.7], [-s * 0.1, 0.7, 0.7], k));
        C.open = 0.1 + 0.5 * k;
        const age = frac(u - 0.72) / 1.7;
        if (age < 0.42) impacts.push({ id: Math.floor(u - 0.72) * 2 + c, age, at: [s * 0.69, -0.42, 1.17] });
        dip = Math.max(dip, bump(ph, 0.72, 0.85));
      }
      P.body.y = -0.03 * dip + 0.01 * Math.sin(t * 5.6);
      P.body.sq = 1 - 0.04 * dip;
      P.body.pitch = 0.08 + 0.04 * dip;
      P.eye.forEach((E, e) => { E.pitch = 0.7 + 0.1 * wander(t, e); E.yaw = 0.35 * Math.sin(t * 1.7 * Math.PI); });
      P.mouth = 0.25 + 0.25 * Math.sin(t * 11);
      P.fx = { type: 'sparks', impacts };
    },
    waiting(t, P) {
      const ph = frac(t / 1.5);
      let y = 0, sq = 1, air = 0;
      if (ph < 0.14) { const k = ph / 0.14; y = -0.045 * Math.sin(k * Math.PI); sq = 1 - 0.09 * Math.sin(k * Math.PI); }
      else if (ph < 0.44) { const k = (ph - 0.14) / 0.3; y = 0.22 * 4 * k * (1 - k); sq = 1.06; air = y; }
      else if (ph < 0.58) { const k = (ph - 0.44) / 0.14; y = -0.035 * Math.sin(k * Math.PI); sq = 1 - 0.08 * Math.sin(k * Math.PI); }
      P.body.y = y; P.body.sq = sq; P.air = air;
      P.body.yaw = -0.12 + 0.05 * Math.sin(t * 0.9);
      const w = Math.sin(t * TAU * 1.4);
      const C = P.claw[1];
      C.w = [1.05, 0.56, 0.4]; C.d = nrm([0.6 * w, 1, 0.2]); C.roll = 0.3 * w;
      C.open = 0.3 + 0.35 * Math.max(0, Math.sin(t * TAU * 2.8));
      P.eye.forEach((E) => { E.pitch = -0.3; E.yaw = 0; E.open = 1.1; });
      P.mouth = 0.85;
      P.fx = { type: 'alert', hop: Math.max(0, y) };
    },
    done(t, P) {
      const T = 3.0, ph = t % T;
      let y = 0, sq = 1, spin = 0, air = 0;
      if (ph < 0.3) { const k = ph / 0.3; y = -0.07 * Math.sin((k * Math.PI) / 2); sq = 1 - 0.12 * Math.sin((k * Math.PI) / 2); }
      else if (ph < 1.0) { const k = (ph - 0.3) / 0.7; y = -0.07 * (1 - k) * (1 - k) + 0.6 * 4 * k * (1 - k); sq = 1.08; spin = sstep(0.05, 0.95, k) * TAU; air = Math.max(0, y); }
      else if (ph < 1.25) { const k = (ph - 1.0) / 0.25; y = -0.06 * Math.sin(k * Math.PI); sq = 1 - 0.12 * Math.sin(k * Math.PI); }
      else {
        const k = ph - 1.25;
        P.body.x = 0.1 * Math.sin(k * TAU * 0.9);
        P.body.roll = 0.08 * Math.sin(k * TAU * 1.8);
        y = 0.03 * Math.abs(Math.sin(k * TAU * 1.8));
        P.gait = { phase: t * 3.0, amp: 0.05, dir: 'side', sign: Math.cos(k * TAU * 0.9) >= 0 ? 1 : -1, lift: 0.07 };
      }
      P.body.y = y; P.body.sq = sq; P.air = air;
      P.body.yaw = -0.18 + spin;
      for (let c = 0; c < 2; c++) {
        const s = c ? 1 : -1, C = P.claw[c];
        const pump = Math.sin(t * TAU * 2.2 + c * Math.PI);
        C.w = [s * 1.05, 0.52 + 0.05 * pump, 0.4]; C.d = nrm([s * 0.15, 1, 0.2]);
        C.open = 0.25 + 0.5 * Math.max(0, Math.sin(t * TAU * 4.4 + c * 1.3));
      }
      P.eye.forEach((E, e) => { E.open = 0.45; E.yaw = 0.3 * Math.sin(t * 6 + e * 2); E.pitch = -0.2; });
      P.mouth = 1;
      const age = ph - 0.62;
      P.fx = { type: 'party', age: age >= 0 ? age : age + T, id: Math.floor((t - 0.62) / T) };
    },
    sleeping(t, P) {
      const br = Math.sin(t * TAU * 0.25);
      P.body.y = -0.1 + 0.012 * br; P.body.sq = 1 + 0.025 * br; P.body.pitch = 0.06; P.body.yaw = -0.3;
      P.spread = 0.95;
      for (let c = 0; c < 2; c++) {
        const s = c ? 1 : -1, C = P.claw[c];
        C.w = [s * 0.72, -0.08, 0.7]; C.d = nrm([-s * 0.7, -0.1, 0.6]); C.open = 0.05;
      }
      P.eye.forEach((E) => { E.open = 0.1; E.pitch = 0.3; E.yaw = 0; });
      P.tap[4] = 0.06 * bump(t % 7, 5.0, 5.25);
      P.mouth = 0.1;
      P.fx = { type: 'zzz' };
    }
  };
  // a still frame per state, for reduced motion
  const STILL = { idle: 1.2, thinking: 0.16, working: 0.32, waiting: 0.45, done: 1.45, sleeping: 1.0 };

  function poseFor(state, t) {
    const P = basePose();
    (POSES[state] || POSES.idle)(t, P);
    return P;
  }

  function gaitOffset(g, i, s, foot) {
    if (!g || g.amp <= 0) return { off: [0, 0, 0], lift: 0 };
    const group = (i + (s > 0 ? 1 : 0)) % 2;
    const ph = frac(g.phase + group * 0.5 + i * 0.07);
    let o, lift = 0;
    if (ph < 0.4) { o = -1 + 2 * sstep(0, 1, ph / 0.4); lift = Math.sin((ph / 0.4) * Math.PI) * g.lift; }
    else o = 1 - (2 * (ph - 0.4)) / 0.6;
    let dir = [1, 0, 0];
    if (g.dir === 'turn') { const r = nrm([foot[0], 0, foot[2]]); dir = [r[2], 0, -r[0]]; }
    return { off: scl(dir, o * g.amp * g.sign), lift };
  }

  function ik2(A, T, La, Lb, pole) {
    const d = sub(T, A), dist0 = len(d) || 1e-4, dn = scl(d, 1 / dist0);
    const dist = clamp(dist0, Math.abs(La - Lb) + 1e-3, La + Lb - 1e-3);
    const a = (La * La - Lb * Lb + dist * dist) / (2 * dist), h = Math.sqrt(Math.max(La * La - a * a, 0));
    let p = sub(pole, scl(dn, dot(pole, dn)));
    p = len(p) < 1e-4 ? [0, 1, 0] : nrm(p);
    return add(add(A, scl(dn, a)), scl(p, h));
  }

  function limb(out, A, B, r0, r1, flatAxis, flat, mat, bend) {
    const d = sub(B, A), L = Math.max(len(d), 1e-4), Y = scl(d, 1 / L);
    let Z = sub(flatAxis, scl(Y, dot(flatAxis, Y)));
    if (len(Z) < 0.15) Z = sub([0, 0, 1], scl(Y, Y[2]));
    if (len(Z) < 0.15) Z = sub([1, 0, 0], scl(Y, Y[0]));
    Z = nrm(Z);
    const X = cross(Y, Z), M = m4basis(X, Y, Z, A);
    out.push({ mesh: 'capsule', M, N: nmat(M), limb: [r0, r1, L, flat], bend: bend || 0, mat });
  }
  function ellip(out, C, X, Y, Z, rx, ry, rz, mat) {
    const M = m4basis(scl(X, rx), scl(Y, ry), scl(Z, rz), C);
    out.push({ mesh: 'sphere', M, N: nmat(M), limb: null, mat });
  }

  function scene(P) {
    const out = [], blobs = [], b = P.body, sq = b.sq;
    const R = m4mul(m4rotY(b.yaw), m4mul(m4rotX(b.pitch), m4rotZ(b.roll)));
    const BR = m4mul(m4tr(b.x, REST_H + b.y, b.z), R);
    const B = m4mul(BR, m4sc(1 / Math.sqrt(sq), sq, 1 / Math.sqrt(sq)));
    const G = m4mul(m4tr(b.x, 0, b.z), m4rotY(b.yaw));
    const bp = (p) => m4pt(B, p), bd = (d) => nrm(m4dir(BR, d));
    const up = bd(UP), bx = bd([1, 0, 0]), bz = bd([0, 0, 1]);

    out.push({ mesh: 'shell', M: B, N: nmat(B), limb: null, mat: MAT.shell });

    // big black eyes set into the face; they glance around by sliding a little, and blink by squashing
    for (let e = 0; e < 2; e++) {
      const s = e ? 1 : -1, E = P.eye[e];
      const x = s * 0.22 + 0.05 * clamp(E.yaw, -1, 1);
      const y = 0.25 - 0.04 * clamp(E.pitch, -1, 1);
      const z = 0.8 * Math.sqrt(Math.max(0, 1 - x * x - (y / 0.66) * (y / 0.66))) - 0.035;
      ellip(out, bp([x, y, z]), bx, up, bz, 0.115, 0.14 * E.open, 0.09, MAT.eye);
    }

    // claws: arm (two segments) out of the side, then a round palm and two thick fingers curling into a C
    const clawTips = [];
    for (let c = 0; c < 2; c++) {
      const s = c ? 1 : -1, C = P.claw[c], A = [s * ARM.anchor[0], ARM.anchor[1], ARM.anchor[2]];
      const K = ik2(A, C.w, ARM.a, ARM.b, nrm([s, -0.6, -0.2]));
      const Wr = add(K, scl(nrm(sub(C.w, K)), ARM.b));
      const Aw = bp(A), Kw = bp(K), Ww = bp(Wr);
      limb(out, Aw, Kw, 0.085, 0.08, up, 0.9, MAT.claw, 0);
      limb(out, Kw, Ww, 0.08, 0.09, up, 0.9, MAT.claw, 0);
      const D = bd(C.d);
      let U = sub(bz, scl(D, dot(bz, D)));
      if (len(U) < 0.2) U = sub(up, scl(D, dot(up, D)));
      U = rotAxis(nrm(U), D, s * C.roll);
      // U faces the viewer so the C opens towards the camera like the logo
      const S = cross(U, D);
      const palm = add(Ww, scl(D, 0.17));
      ellip(out, palm, U, D, S, 0.17, 0.21, 0.13, MAT.claw);
      const lo = add(palm, add(scl(D, 0.12), scl(S, -0.07)));
      const hi = add(palm, add(scl(D, 0.12), scl(S, 0.07)));
      const half = 0.22 + C.open * 0.5;
      const ld = rotAxis(D, U, -half), hd = rotAxis(D, U, half);
      limb(out, lo, add(lo, scl(ld, 0.3)), 0.09, 0.034, U, 0.8, MAT.claw, -0.62);
      limb(out, hi, add(hi, scl(hd, 0.3)), 0.09, 0.034, U, 0.8, MAT.claw, 0.62);
      clawTips.push(add(lo, scl(ld, 0.3)));
    }

    // short legs: two-bone IK to the ankle, then a tapered tip to the foot
    const feet = [];
    for (let side = 0; side < 2; side++) {
      const s = side ? 1 : -1;
      for (let i = 0; i < LEGS.length; i++) {
        const Lg = LEGS[i], idx = side * LEGS.length + i;
        const H = bp([s * Lg.hip[0], Lg.hip[1], Lg.hip[2]]);
        const r = FOOT_R * P.spread * (1 - P.air * 0.2);
        let foot = [s * Math.sin(Lg.a) * r, 0, Math.cos(Lg.a) * r];
        const g = gaitOffset(P.gait, i, s, foot);
        foot = add(foot, g.off);
        const lift = g.lift + P.tap[idx] + P.air * 0.9;
        const F = m4pt(G, [foot[0], lift, foot[2]]);
        const outw = nrm([F[0] - H[0], 0, F[2] - H[2]]);
        const Pk = add(F, add([0, 0.13, 0], scl(outw, -0.09)));
        const K = ik2(H, Pk, 0.24, 0.22, UP);
        const Ae = add(K, scl(nrm(sub(Pk, K)), 0.22));
        const Fe = add(Ae, sub(F, Pk));
        const flat = nrm(cross(outw, UP));
        limb(out, H, K, 0.075, 0.068, flat, 0.85, MAT.leg, 0);
        limb(out, K, Ae, 0.068, 0.058, flat, 0.85, MAT.leg, 0);
        limb(out, Ae, Fe, 0.056, 0.026, flat, 0.85, MAT.leg, 0);
        feet.push(Fe);
      }
    }

    // soft contact shadows
    const hb = REST_H + b.y;
    blobs.push([b.x, b.z, 1.0, 0.55 * clamp(1.15 - (hb - REST_H) * 1.6, 0.2, 1.1)]);
    for (const f of feet) blobs.push([f[0], f[2], 0.12, 0.5 * clamp(1 - f[1] * 6, 0, 1)]);
    for (const tp of clawTips) if (tp[1] < 0.3) blobs.push([tp[0], tp[2], 0.15, 0.5 * (1 - tp[1] / 0.3)]);

    const fx = {
      head: bp([0, 0.6, 0.35]),
      above: bp([0.3, 0.95, 0.2]),
      top: bp([0, 0.95, 0.25]),
      center: [b.x, REST_H + 1.0, b.z],
      impacts: P.fx && P.fx.impacts ? P.fx.impacts.map((im) => ({ ...im, p: bp(im.at) })) : []
    };
    return { out, blobs, fx, up };
  }

  // ---------- 2D effects drawn over the render ----------
  function star4(ctx, x, y, r, rot) {
    ctx.beginPath();
    for (let k = 0; k < 8; k++) {
      const a = rot + (k * Math.PI) / 4, rr = k % 2 ? r * 0.36 : r;
      const px = x + Math.cos(a) * rr, py = y + Math.sin(a) * rr;
      if (k) ctx.lineTo(px, py); else ctx.moveTo(px, py);
    }
    ctx.closePath(); ctx.fill();
  }
  function dotc(ctx, x, y, r) { ctx.beginPath(); ctx.arc(x, y, r, 0, TAU); ctx.fill(); }

  function drawFX(ctx, P, fx, proj, S, t) {
    const f = P.fx;
    if (!f) return;
    ctx.save();
    ctx.lineCap = 'round'; ctx.lineJoin = 'round';
    if (f.type === 'think') {
      const a = proj(fx.above), h = proj(fx.head);
      const bx = a[0] + 0.3 * S, by = a[1] - 0.3 * S;
      ctx.fillStyle = '#EDE9E4';
      dotc(ctx, mix(h[0], bx, 0.42) + 0.06 * S, mix(h[1], by, 0.42), 0.04 * S);
      dotc(ctx, mix(h[0], bx, 0.66) + 0.04 * S, mix(h[1], by, 0.66), 0.065 * S);
      ctx.beginPath(); ctx.ellipse(bx, by, 0.36 * S, 0.24 * S, 0, 0, TAU); ctx.fill();
      for (let i = 0; i < 3; i++) {
        const al = 0.3 + 0.7 * Math.max(0, Math.sin(t * 3.2 - i * 0.8));
        ctx.fillStyle = `rgba(20,19,18,${al.toFixed(3)})`;
        dotc(ctx, bx + (i - 1) * 0.16 * S, by, 0.045 * S);
      }
    } else if (f.type === 'alert') {
      const a = proj(fx.top);
      const cx = a[0] + 0.06 * S, cy = a[1] - 0.3 * S - f.hop * 0.4 * S, r = 0.17 * S;
      ctx.fillStyle = '#F2B53B'; dotc(ctx, cx, cy, r);
      ctx.strokeStyle = '#141312'; ctx.lineWidth = 0.06 * S;
      ctx.beginPath(); ctx.moveTo(cx, cy - 0.075 * S); ctx.lineTo(cx, cy + 0.02 * S); ctx.stroke();
      ctx.fillStyle = '#141312'; dotc(ctx, cx, cy + 0.085 * S, 0.033 * S);
    } else if (f.type === 'zzz') {
      const a = proj(fx.head);
      ctx.lineWidth = 0.03 * S;
      for (let i = 0; i < 3; i++) {
        const k = frac(t / 3.2 + i / 3), x = a[0] + 0.2 * S + k * 0.4 * S, y = a[1] - 0.1 * S - k * 0.8 * S, z = (0.09 + 0.1 * k) * S;
        ctx.strokeStyle = `rgba(181,175,168,${Math.sin(k * Math.PI).toFixed(3)})`;
        ctx.beginPath(); ctx.moveTo(x - z / 2, y - z / 2); ctx.lineTo(x + z / 2, y - z / 2); ctx.lineTo(x - z / 2, y + z / 2); ctx.lineTo(x + z / 2, y + z / 2); ctx.stroke();
      }
    } else if (f.type === 'sparks') {
      for (const im of fx.impacts) {
        const life = 1 - im.age / 0.42;
        if (im.age < 0.1) {
          const c = proj(im.p), g = ctx.createRadialGradient(c[0], c[1], 0, c[0], c[1], 0.16 * S);
          g.addColorStop(0, `rgba(255,236,180,${(1 - im.age / 0.1).toFixed(3)})`); g.addColorStop(1, 'rgba(255,200,87,0)');
          ctx.fillStyle = g; dotc(ctx, c[0], c[1], 0.16 * S);
        }
        for (let i = 0; i < 9; i++) {
          const h1 = hash1(i * 7.3 + im.id * 1.9), h2 = hash1(i * 3.7 + im.id * 5.3), h3 = hash1(i * 9.2 + im.id * 2.1);
          const ang = TAU * h1, sp = 0.7 + 0.9 * h2;
          const v = [Math.cos(ang) * sp, 1.0 + 1.6 * h3, Math.sin(ang) * sp * 0.6 + 0.3];
          const at = (a) => add(im.p, add(scl(v, a), [0, -3.2 * a * a, 0]));
          const A = proj(at(im.age)), B2 = proj(at(Math.max(0, im.age - 0.035)));
          ctx.strokeStyle = `rgba(255,200,87,${life.toFixed(3)})`; ctx.lineWidth = 0.022 * S;
          ctx.beginPath(); ctx.moveTo(B2[0], B2[1]); ctx.lineTo(A[0], A[1]); ctx.stroke();
          ctx.strokeStyle = `rgba(255,248,230,${life.toFixed(3)})`; ctx.lineWidth = 0.008 * S;
          ctx.beginPath(); ctx.moveTo(B2[0], B2[1]); ctx.lineTo(A[0], A[1]); ctx.stroke();
        }
      }
    } else if (f.type === 'party') {
      const age = f.age, life = 1 - age / 1.9;
      if (life > 0) {
        const cols = ['#FFC857', '#8DBDE8', '#9AD48A', '#F08552'];
        for (let i = 0; i < 14; i++) {
          const h1 = hash1(i * 4.1 + f.id * 1.3), h2 = hash1(i * 6.7 + f.id * 2.9);
          const ang = (TAU * i) / 14 + h1 * 0.4, sp = 1.2 + 0.9 * h2;
          const v = [Math.cos(ang) * sp, Math.sin(ang) * sp * 0.75 + 0.9, 0.3 * h1];
          const p = proj(add(fx.center, add(scl(v, age), [0, -1.6 * age * age, 0])));
          ctx.globalAlpha = Math.min(1, life * 2);
          ctx.fillStyle = cols[i % 4];
          star4(ctx, p[0], p[1], (0.05 + 0.035 * h2) * S, age * 4 + i);
        }
        ctx.globalAlpha = 1;
      }
    }
    ctx.restore();
  }

  // ---------- GL ----------
  let gl = null, glc = null, prog = null, gprog = null, failed = false;
  const U = {}, GU = {}, meshes = {};

  function compile(src, type) {
    const s = gl.createShader(type);
    gl.shaderSource(s, src); gl.compileShader(s);
    if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(s));
    return s;
  }
  function link(vs, fs) {
    const p = gl.createProgram();
    gl.attachShader(p, compile(vs, gl.VERTEX_SHADER)); gl.attachShader(p, compile(fs, gl.FRAGMENT_SHADER));
    gl.linkProgram(p);
    if (!gl.getProgramParameter(p, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(p));
    return p;
  }
  function upload(m) {
    const vao = gl.createVertexArray();
    gl.bindVertexArray(vao);
    const buf = (data, loc, size) => {
      const b = gl.createBuffer();
      gl.bindBuffer(gl.ARRAY_BUFFER, b); gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(data), gl.STATIC_DRAW);
      gl.enableVertexAttribArray(loc); gl.vertexAttribPointer(loc, size, gl.FLOAT, false, 0, 0);
    };
    buf(m.P, 0, 3); buf(m.N, 1, 3); buf(m.T, 2, 1);
    const ib = gl.createBuffer();
    gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, ib); gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, new Uint16Array(m.I), gl.STATIC_DRAW);
    gl.bindVertexArray(null);
    return { vao, n: m.I.length };
  }
  function init() {
    if (gl) return true;
    if (failed) return false;
    try {
      glc = document.createElement('canvas');
      glc.width = 2; glc.height = 2;
      gl = glc.getContext('webgl2', { alpha: true, premultipliedAlpha: true, antialias: true, preserveDrawingBuffer: false });
      if (!gl) throw new Error('WebGL2 is not available');
      prog = link(VS, FS); gprog = link(GVS, GFS);
      for (const k of ['u_vp', 'u_model', 'u_nmat', 'u_kind', 'u_limb', 'u_bend', 'u_cam', 'u_up', 'u_col', 'u_shade', 'u_mat', 'u_spec2', 'u_decal', 'u_mouth']) U[k] = gl.getUniformLocation(prog, k);
      GU.vp = gl.getUniformLocation(gprog, 'u_vp'); GU.blob = gl.getUniformLocation(gprog, 'u_blob'); GU.nb = gl.getUniformLocation(gprog, 'u_nb');
      meshes.sphere = upload(meshSphere(40, 28));
      meshes.capsule = upload(meshCapsule(22, 8, 6));
      meshes.shell = upload(meshShell());
      meshes.ground = upload({ P: [-5, 0, -5, 5, 0, -5, 5, 0, 5, -5, 0, 5], N: new Array(12).fill(0), T: [0, 0, 0, 0], I: [0, 1, 2, 0, 2, 3] });
      return true;
    } catch (e) {
      console.warn('RcFerris:', e);
      failed = true; gl = null;
      return false;
    }
  }

  function draw(it, t) {
    const rect = it.canvas.getBoundingClientRect();
    if (!rect.width || !rect.height) return;
    const dpr = Math.min(window.devicePixelRatio || 1, 2);
    let cw = Math.round(rect.width * dpr), ch = Math.round(rect.height * dpr);
    const cap = 1400 / Math.max(cw, ch);
    if (cap < 1) { cw = Math.round(cw * cap); ch = Math.round(ch * cap); }
    if (cw < 4 || ch < 4) return;
    if (it.canvas.width !== cw || it.canvas.height !== ch) { it.canvas.width = cw; it.canvas.height = ch; }
    if (glc.width < cw || glc.height < ch) { glc.width = Math.max(glc.width, cw); glc.height = Math.max(glc.height, ch); }

    const P = poseFor(it.state, t);
    const { out, blobs, fx, up } = scene(P);
    const bh = ch / (1 + MARGIN.top + MARGIN.bot), bw = cw / (1 + 2 * MARGIN.x);
    const n = 0.5, t0 = n * Math.tan(CAM.fov / 2), r0 = t0 * (bw / bh);
    const proj = frustum(-r0 * (1 + 2 * MARGIN.x), r0 * (1 + 2 * MARGIN.x), -t0 * (1 + 2 * MARGIN.bot), t0 * (1 + 2 * MARGIN.top), n, 40);
    const VP = m4mul(proj, lookAt(CAM.eye, CAM.target, UP));

    gl.viewport(0, 0, cw, ch);
    gl.enable(gl.SCISSOR_TEST); gl.scissor(0, 0, cw, ch);
    gl.clearColor(0, 0, 0, 0); gl.clearDepth(1);
    gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);

    gl.useProgram(gprog);
    gl.disable(gl.DEPTH_TEST); gl.depthMask(false);
    gl.enable(gl.BLEND); gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
    gl.uniformMatrix4fv(GU.vp, false, VP);
    const arr = new Float32Array(48);
    blobs.slice(0, 12).forEach((bl, i) => arr.set(bl, i * 4));
    gl.uniform4fv(GU.blob, arr); gl.uniform1i(GU.nb, Math.min(12, blobs.length));
    gl.bindVertexArray(meshes.ground.vao);
    gl.drawElements(gl.TRIANGLES, meshes.ground.n, gl.UNSIGNED_SHORT, 0);

    gl.disable(gl.BLEND); gl.enable(gl.DEPTH_TEST); gl.depthMask(true);
    gl.useProgram(prog);
    gl.uniformMatrix4fv(U.u_vp, false, VP);
    gl.uniform3fv(U.u_cam, CAM.eye); gl.uniform3fv(U.u_up, up);
    gl.uniform1f(U.u_mouth, P.mouth);
    for (const d of out) {
      const m = meshes[d.mesh], mt = d.mat;
      gl.bindVertexArray(m.vao);
      gl.uniformMatrix4fv(U.u_model, false, d.M); gl.uniformMatrix3fv(U.u_nmat, false, d.N);
      if (d.limb) { gl.uniform1i(U.u_kind, 1); gl.uniform4fv(U.u_limb, d.limb); gl.uniform1f(U.u_bend, d.bend); }
      else gl.uniform1i(U.u_kind, 0);
      gl.uniform3fv(U.u_col, mt.col); gl.uniform3fv(U.u_shade, mt.shade);
      gl.uniform4fv(U.u_mat, mt.m); gl.uniform1f(U.u_spec2, mt.spec2); gl.uniform1i(U.u_decal, mt.decal);
      gl.drawElements(gl.TRIANGLES, m.n, gl.UNSIGNED_SHORT, 0);
    }
    gl.bindVertexArray(null);

    const ctx = it.ctx;
    ctx.setTransform(1, 0, 0, 1, 0, 0);
    ctx.clearRect(0, 0, cw, ch);
    ctx.drawImage(glc, 0, glc.height - ch, cw, ch, 0, 0, cw, ch);
    const toScreen = (p) => {
      const x = VP[0] * p[0] + VP[4] * p[1] + VP[8] * p[2] + VP[12];
      const y = VP[1] * p[0] + VP[5] * p[1] + VP[9] * p[2] + VP[13];
      const w = VP[3] * p[0] + VP[7] * p[1] + VP[11] * p[2] + VP[15];
      return [((x / w) * 0.5 + 0.5) * cw, (1 - ((y / w) * 0.5 + 0.5)) * ch];
    };
    drawFX(ctx, P, fx, toScreen, bh, t);
  }

  // ---------- instances and the loop ----------
  const insts = new Set();
  let raf = 0, reduce = false, mq = null, frozen = null;

  function frame() {
    raf = 0;
    if (!insts.size || !gl) return;
    const t = frozen != null ? frozen : performance.now() / 1000;
    for (const it of insts) {
      if (!it.visible) continue;
      const tt = reduce && frozen == null ? (STILL[it.state] ?? 1) : t + it.offset;
      try { draw(it, tt); } catch (e) { console.warn('RcFerris:', e); }
    }
    if (!reduce && frozen == null) raf = requestAnimationFrame(frame);
  }
  function kick() { if (!raf) raf = requestAnimationFrame(frame); }
  function watchMotion() {
    if (mq || !window.matchMedia) return;
    mq = window.matchMedia('(prefers-reduced-motion: reduce)');
    reduce = mq.matches;
    const on = () => { reduce = mq.matches; kick(); };
    if (mq.addEventListener) mq.addEventListener('change', on); else if (mq.addListener) mq.addListener(on);
  }

  function attach(canvas, opts) {
    if (!canvas || !init()) return null;
    const ctx = canvas.getContext('2d');
    if (!ctx) return null;
    const it = { canvas, ctx, state: STATES.includes(opts && opts.state) ? opts.state : 'idle', offset: (opts && opts.offset) || 0, visible: true };
    if ('IntersectionObserver' in window) {
      it.io = new IntersectionObserver((es) => { for (const e of es) it.visible = e.isIntersecting; if (it.visible) kick(); });
      it.io.observe(canvas);
    }
    if ('ResizeObserver' in window) { it.ro = new ResizeObserver(() => kick()); it.ro.observe(canvas); }
    insts.add(it);
    watchMotion();
    kick();
    return {
      set(o) {
        if (o && STATES.includes(o.state) && o.state !== it.state) { it.state = o.state; kick(); }
      },
      detach() {
        insts.delete(it);
        if (it.io) it.io.disconnect();
        if (it.ro) it.ro.disconnect();
      }
    };
  }

  window.RcFerris = {
    attach,
    STATES,
    MARGIN,
    freeze(t) { frozen = t; kick(); },
    unfreeze() { frozen = null; kick(); }
  };
})();
