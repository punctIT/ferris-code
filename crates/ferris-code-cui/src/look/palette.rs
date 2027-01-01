use appcui::graphics::Color;
use toml::Table;

macro_rules! palette {
    ($($name:ident)*) => {
        #[derive(Debug, Clone, Copy, PartialEq)]
        pub struct Palette {
            $(pub $name: Color,)*
        }

        impl Palette {
            pub(super) fn read(written: &Table) -> Option<Self> {
                let color = |name: &str| parse(written.get(name)?.as_str()?);
                Some(Self { $($name: color(stringify!($name))?,)* })
            }
        }
    };
}

palette! {
    bg text accent

    sidebar code_bg surface selected
    border input_border

    strong secondary note muted disabled code_text

    accent_text on_accent inline_code ferris

    green diff_add_bg diff_add_text diff_add_gutter
    red diff_del_bg diff_del_text diff_del_gutter
    blue yellow number function
}

fn parse(written: &str) -> Option<Color> {
    let digits = written.strip_prefix('#').filter(|d| d.len() == 6)?;
    let rgb = u32::from_str_radix(digits, 16).ok()?;
    let [_, r, g, b] = rgb.to_be_bytes();
    Some(Color::from_rgb(r, g, b))
}
