mod tones;

use crate::look::painted;
use crate::pixels::{Canvas, Shade, band, grain, mix, noise, rise};

pub use tones::Tones;

pub const WIDTH: u32 = 76;
pub const HEIGHT: u32 = 13;
pub const GROUND: f64 = 22.0;

const HORIZON: f64 = 13.0;
const SHORE: f64 = 20.8;
const SUN: (f64, f64) = (0.77, 10.5);
const RADIUS: f64 = 6.6;

pub fn paint(canvas: &mut Canvas, back: Shade, now: f64) {
    let tones = tones::now();
    let (wide, tall) = (canvas.width as f64, canvas.height as f64);
    for row in 0..canvas.height {
        let y = row as f64;
        for column in 0..canvas.width {
            let x = column as f64;
            let side = rise(0.0, 13.0, x.min(wide - 1.0 - x) + 0.5);
            let fade = side * rise(tall, tall - 3.5, y + 0.5);
            let from_sun = x + 0.5 - wide * SUN.0;
            let shade = if y < HORIZON {
                sky(tones, back, (x, y), from_sun, now)
            } else {
                water_or_sand(tones, (x, y), from_sun, now)
            };
            let shade = mix(back, shade, band(fade, 10.0));
            canvas.put(column, row, Some(painted(shade)));
        }
    }
}

fn sky(tones: &Tones, back: Shade, (x, y): (f64, f64), from_sun: f64, now: f64) -> Shade {
    let depth = y / HORIZON;
    let warmth = 0.55 + 0.45 * (-(from_sun / 32.0).powi(2)).exp();
    let mut shade = mix(back, tones.dusk, band(depth.powf(1.8) * warmth, 7.0));
    let height = y + 0.5 - SUN.1;
    let far = from_sun.hypot(height);
    let glow = (-(far - RADIUS).max(0.0) / 4.6).exp() * 0.55;
    shade = mix(shade, tones.glow, band(glow, 7.0));
    let cloud = noise((x + now * 0.5) / 12.0 + 5.0, y * 0.8 + 2.0) * rise(0.3, 0.75, depth);
    if far < RADIUS {
        let down = (height + RADIUS) / (2.0 * RADIUS) * 1.5 - 0.1;
        let sun = mix(tones.high, tones.low, band(down, 6.0));
        return mix(sun, tones.cloud, if cloud > 0.7 { 0.3 } else { 0.0 });
    }
    if cloud > 0.6 {
        shade = mix(shade, tones.cloud, 0.5);
    }
    let is_star = depth < 0.6 && far > RADIUS + 4.0;
    let star = tones
        .star
        .filter(|_| is_star && grain(x * 3.0 + 1.0, y * 7.0 + 2.0) > 0.984);
    star.map_or(shade, |star| {
        let twinkle = 0.5 + 0.5 * (now * 1.7 + grain(x, y) * 20.0).sin();
        mix(shade, star, 0.15 + 0.5 * twinkle)
    })
}

fn water_or_sand(tones: &Tones, (x, y): (f64, f64), from_sun: f64, now: f64) -> Shade {
    let edge = SHORE + 1.6 * (x / 9.0 + 0.6).sin() + 1.2 * (noise(x / 5.0, 3.0) - 0.5);
    let reach = edge + 1.7 * (now * 0.75 + x / 26.0).sin() - y;
    if reach > 0.0 {
        water(tones, (x, y), from_sun, reach, now)
    } else {
        sand(tones, (x, y), y - edge)
    }
}

fn water(tones: &Tones, (x, y): (f64, f64), from_sun: f64, reach: f64, now: f64) -> Shade {
    if reach < 1.0 {
        return tones.foam;
    }
    let near = (y + 0.5 - HORIZON) / (SHORE - HORIZON);
    let mut shade = mix(tones.far, tones.near, band(near, 5.0));
    let drift = 2.0 * noise(x / 7.0, y + now * 0.2);
    let wave = (x * 0.30 / (0.55 + near) + y * 2.4 + now * 1.1 + drift).sin();
    if wave > 0.82 {
        shade = mix(shade, tones.crest, 0.35 + 0.35 * near);
    }
    let spread = (2.5 + 8.0 * near) * (0.55 + 0.75 * noise(y * 1.7, now * 0.8));
    let is_lit = (from_sun + 1.5 * (now + y * 1.9).sin()).abs() < spread;
    if is_lit && noise(x / 2.6 + now * 0.7, y * 3.1) > 0.3 {
        let glint = mix(tones.high, tones.low, band(near * 1.1, 4.0));
        shade = mix(glint, tones.near, 0.12 + 0.25 * near);
    }
    let is_froth = reach < 2.0 && noise(x / 3.0, now * 0.5) > 0.6;
    mix(shade, tones.foam, if is_froth { 0.4 } else { 0.0 })
}

fn sand(tones: &Tones, (x, y): (f64, f64), from_edge: f64) -> Shade {
    let light = 0.35 + 0.55 * noise(x / 5.0, y / 1.5) - (y - SHORE) / 43.0;
    let shade = mix(tones.dim, tones.lit, band(light, 4.0));
    let shade = mix(shade, tones.wet, band(rise(3.4, 0.4, from_edge) * 0.8, 3.0));
    let is_shell = grain(x, y) > 0.968;
    mix(shade, tones.foam, if is_shell { 0.3 } else { 0.0 })
}
