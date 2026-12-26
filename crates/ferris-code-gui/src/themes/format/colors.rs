use std::collections::BTreeMap;

use eframe::egui::Color32;

use crate::themes::usual;
use crate::ui::theme::contrast::{contrast, readable};
use crate::ui::theme::{Palette, hex};

pub(super) type Written = BTreeMap<String, String>;

pub(in crate::themes) const OF_THE_ACCENT: [&str; 5] = [
    "accent",
    "accent_text",
    "accent_hover",
    "on_accent",
    "inline_code",
];

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Colors(BTreeMap<String, Color32>);

impl Colors {
    pub(super) fn read(written: Written, part: &str) -> Result<Self, String> {
        let read = |(name, value): (String, String)| {
            if !Palette::NAMES.contains(&name.as_str()) {
                return Err(format!("[{part}] knows no colour called {name}."));
            }
            let color = parse(&value)
                .ok_or_else(|| format!("[{part}] {name}: {value} is not a colour like #1E88E5."))?;
            Ok((name, color))
        };
        written
            .into_iter()
            .map(read)
            .collect::<Result<_, _>>()
            .map(Self)
    }

    pub fn with_accent(&self, accent: Color32) -> Self {
        let mut colors = self.0.clone();
        for name in OF_THE_ACCENT {
            colors.remove(name);
        }
        colors.insert("accent".into(), accent);
        Self(colors)
    }

    pub fn palette(&self, light: bool) -> Palette {
        filled(&self.0, usual(light))
    }

    #[cfg(test)]
    pub(in crate::themes) fn names(&self) -> Vec<&str> {
        self.0.keys().map(String::as_str).collect()
    }

    pub(in crate::themes) fn whole(&self) -> Palette {
        let mut palette = Palette::of(Color32::BLACK);
        self.put(&mut palette);
        palette
    }

    fn put(&self, palette: &mut Palette) {
        for (name, color) in &self.0 {
            if let Some(place) = palette.get_mut(name) {
                *place = *color;
            }
        }
    }
}

pub fn parse(written: &str) -> Option<Color32> {
    let digits = written.trim().strip_prefix('#')?;
    let long = match digits.len() {
        3 => digits.chars().flat_map(|digit| [digit, digit]).collect(),
        6 => digits.to_owned(),
        _ => return None,
    };
    let is_plain = long.bytes().all(|digit| digit.is_ascii_hexdigit());
    is_plain.then(|| u32::from_str_radix(&long, 16).ok().map(hex))?
}

pub fn written(color: Color32) -> String {
    format!("#{:02X}{:02X}{:02X}", color.r(), color.g(), color.b())
}

fn parts(color: Color32) -> [f32; 3] {
    [color.r(), color.g(), color.b()].map(f32::from)
}

fn color_of(parts: [f32; 3]) -> Color32 {
    let [r, g, b] = parts.map(|part| part.round().clamp(0.0, 255.0) as u8);
    Color32::from_rgb(r, g, b)
}

fn place_between(color: Color32, from: Color32, to: Color32) -> f32 {
    let (color, from, to) = (parts(color), parts(from), parts(to));
    let along = |i: usize| to[i] - from[i];
    let whole: f32 = (0..3).map(|i| along(i) * along(i)).sum();
    let part: f32 = (0..3).map(|i| (color[i] - from[i]) * along(i)).sum();
    part / whole.max(1.0)
}

fn at_place(place: f32, from: Color32, to: Color32) -> Color32 {
    let (from, to) = (parts(from), parts(to));
    color_of([0, 1, 2].map(|i| from[i] + (to[i] - from[i]) * place))
}

fn filled(given: &BTreeMap<String, Color32>, usual: &Palette) -> Palette {
    let given = Colors(given.clone());
    let mut p = *usual;
    given.put(&mut p);

    let between = |color: Color32| {
        let place = place_between(color, usual.bg, usual.text);
        at_place(place, p.bg, p.text)
    };
    let under = |color: Color32, ink: Color32| {
        let place = place_between(color, usual.bg, ink);
        at_place(place, p.bg, ink)
    };
    let mut made = Palette {
        sidebar: between(usual.sidebar),
        code_bg: between(usual.code_bg),
        preview_bg: between(usual.preview_bg),
        tasks_bg: between(usual.tasks_bg),
        surface: between(usual.surface),
        selected: between(usual.selected),
        segment_on: between(usual.segment_on),
        divider: between(usual.divider),
        border: between(usual.border),
        input_border: between(usual.input_border),
        strong: between(usual.strong),
        text_row: between(usual.text_row),
        secondary: between(usual.secondary),
        note: between(usual.note),
        muted: between(usual.muted),
        disabled: between(usual.disabled),
        code_text: between(usual.code_text),
        accent_text: p.accent,
        accent_hover: at_place(0.22, p.accent, p.text),
        on_accent: ink_on(p.accent),
        inline_code: at_place(0.25, p.accent, p.text),
        green_badge: under(usual.green_badge, usual.green),
        diff_add_bg: under(usual.diff_add_bg, usual.green),
        diff_del_bg: under(usual.diff_del_bg, usual.red),
        ..p
    };
    given.put(&mut made);

    let Palette {
        bg,
        sidebar,
        surface,
        selected,
        code_bg,
        diff_add_bg,
        diff_del_bg,
        ..
    } = made;
    for (ink, on) in [
        (&mut made.text_row, &[bg, sidebar][..]),
        (&mut made.secondary, &[sidebar, surface]),
        (&mut made.note, &[selected]),
        (&mut made.muted, &[sidebar, surface]),
        (&mut made.code_text, &[code_bg]),
        (&mut made.accent_text, &[surface, bg]),
        (&mut made.inline_code, &[surface, bg]),
        (&mut made.green, &[bg]),
        (&mut made.red, &[bg]),
        (&mut made.blue, &[surface]),
        (&mut made.diff_add_text, &[diff_add_bg]),
        (&mut made.diff_del_text, &[diff_del_bg]),
        (&mut made.number, &[code_bg]),
        (&mut made.function, &[code_bg]),
    ] {
        *ink = readable(*ink, on);
    }
    given.put(&mut made);
    made
}

fn ink_on(back: Color32) -> Color32 {
    let (dark, light) = (hex(0x140E0B), Color32::WHITE);
    if contrast(dark, back) >= contrast(light, back) {
        dark
    } else {
        light
    }
}
