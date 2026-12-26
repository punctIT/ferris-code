fn turned(color: vec3f, angle: f32) -> vec3f {
    let axis = vec3f(0.57735027);
    let c = cos(angle);
    return color * c + cross(axis, color) * sin(angle) + axis * dot(axis, color) * (1.0 - c);
}

struct Lamp {
    at: vec2f,
    wander: vec2f,
    reach: f32,
    secs: f32,
    phase: f32,
    hue: f32,
}

const LAMPS = array<Lamp, 4>(
    Lamp(vec2f(0.88, 0.16), vec2f(0.05, 0.07), 0.62, 60.0, 0.0, 0.0),
    Lamp(vec2f(0.16, 0.86), vec2f(0.07, 0.05), 0.58, 72.0, 1.9, 0.75),
    Lamp(vec2f(0.62, 1.02), vec2f(0.09, 0.05), 0.48, 90.0, 3.4, -0.65),
    Lamp(vec2f(0.30, 0.02), vec2f(0.08, 0.04), 0.40, 80.0, 5.1, 0.35),
);

fn lit(lamp: Lamp, p: vec2f) -> f32 {
    let drift = vec2f(sway(lamp.secs, lamp.phase), sway(1.25 * lamp.secs, 2.0 * lamp.phase));
    let rise = vec2f(0.0, 0.10 * (1.0 - scene.presence));
    let at = (lamp.at + lamp.wander * drift + rise) * scene.size;
    let breath = 1.0 + 0.08 * sway(0.5 * lamp.secs, lamp.phase);
    let far = length(p - at) / (lamp.reach * breath * length(scene.size) * 0.7);
    return exp(-3.2 * far * far);
}

@fragment
fn lights(in: Corner) -> @location(0) vec4f {
    let p = in.at;
    var color = scene.ground.rgb;
    var lamps = LAMPS;
    for (var i = 0; i < 4; i++) {
        let lamp = lamps[i];
        let tint = clamp(turned(scene.accent.rgb, lamp.hue), vec3f(0.0), vec3f(1.0));
        let strength = mix(0.34, 0.30, scene.light);
        color = mix(color, tint, strength * lit(lamp, p));
    }
    let edge = 2.0 * p / scene.size - 1.0;
    color *= 1.0 - mix(0.16, 0.02, scene.light) * smoothstep(0.6, 1.7, dot(edge, edge));
    return vec4f(color, 1.0);
}
