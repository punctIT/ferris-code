use std::f64::consts::TAU;

use appcui::graphics::Color;

pub type Shade = [f64; 3];

pub fn shade(color: Color) -> Shade {
    match color {
        Color::RGB(r, g, b) => [r, g, b].map(f64::from),
        _ => [0.0; 3],
    }
}

pub fn mix(from: Shade, to: Shade, share: f64) -> Shade {
    std::array::from_fn(|i| from[i] + (to[i] - from[i]) * share.clamp(0.0, 1.0))
}

pub fn rise(from: f64, to: f64, value: f64) -> f64 {
    let share = ((value - from) / (to - from)).clamp(0.0, 1.0);
    share * share * (3.0 - 2.0 * share)
}

pub fn band(value: f64, count: f64) -> f64 {
    (value.clamp(0.0, 1.0) * count).round() / count
}

pub fn fract(value: f64) -> f64 {
    value - value.floor()
}

pub fn swing(time: f64, period: f64) -> f64 {
    (time / period * TAU).sin()
}

pub fn grain(x: f64, y: f64) -> f64 {
    fract((x * 127.1 + y * 311.7).sin() * 43_758.545)
}

pub fn noise(x: f64, y: f64) -> f64 {
    let (column, row) = (x.floor(), y.floor());
    let (right, down) = (rise(0.0, 1.0, x - column), rise(0.0, 1.0, y - row));
    let along = |row: f64| {
        let (from, to) = (grain(column, row), grain(column + 1.0, row));
        from + (to - from) * right
    };
    let (upper, lower) = (along(row), along(row + 1.0));
    upper + (lower - upper) * down
}
