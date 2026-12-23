#[derive(Clone, Copy, Debug)]
pub struct Material {
    pub col: [f32; 3],
    pub shade: [f32; 3],
    pub m: [f32; 4],
    pub spec2: f32,
    pub decal: Decal,
    pub glow: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decal {
    None = 0,
    Mouth = 1,
    LaptopLid = 2,
    Emblem = 3,
    Planks = 4,
    Question = 5,
    Stripes = 6,
}

pub const fn rgb(hex: u32) -> [f32; 3] {
    [
        ((hex >> 16) & 255) as f32 / 255.0,
        ((hex >> 8) & 255) as f32 / 255.0,
        (hex & 255) as f32 / 255.0,
    ]
}

const fn toon(col: u32, shade: u32, m: [f32; 4]) -> Material {
    Material {
        col: rgb(col),
        shade: rgb(shade),
        m,
        spec2: 0.0,
        decal: Decal::None,
        glow: 0.0,
    }
}

const fn matte(col: u32, shade: u32) -> Material {
    toon(col, shade, [0.01, 0.25, 0.12, 0.2])
}

const fn shiny(col: u32, shade: u32) -> Material {
    toon(col, shade, [0.03, 0.85, 0.35, 0.2])
}

impl Material {
    pub const fn with(mut self, decal: Decal) -> Self {
        self.decal = decal;
        self
    }

    pub const fn glowing(mut self, glow: f32) -> Self {
        self.glow = glow;
        self
    }
}

pub const SHELL: Material = toon(0xF74C00, 0xB8320A, [0.014, 0.8, 0.45, 0.35]).with(Decal::Mouth);
pub const CLAW: Material = toon(0xF74C00, 0xB8320A, [0.016, 0.75, 0.45, 0.3]);
pub const LEG: Material = toon(0xE04300, 0x9C2806, [0.012, 0.45, 0.3, 0.25]);
pub const EYE: Material = Material {
    spec2: 1.0,
    ..toon(0x161111, 0x070505, [0.06, 1.0, 0.2, 0.0])
};

pub const ALUMINIUM: Material = shiny(0xC9CED6, 0x7F8793);
pub const LID: Material = ALUMINIUM.with(Decal::LaptopLid);
pub const GRAPHITE: Material = matte(0x3A3D45, 0x1E2026);
pub const RUBBER: Material = matte(0x26272C, 0x121317);
pub const PLASTIC: Material = shiny(0xF1EEE9, 0xB2ABA2);
pub const MINT: Material = shiny(0x5CD6A9, 0x2C8F6E);
pub const SKY: Material = shiny(0x5BA8F5, 0x2C62AE);
pub const ROSE: Material = shiny(0xF2637E, 0xA83049);
pub const HONEY: Material = shiny(0xFFC857, 0xC98A1E);
pub const GOLD: Material = shiny(0xFFC93C, 0xB87A12);
pub const STEEL: Material = shiny(0xA9B4C2, 0x5E6876);
pub const COFFEE: Material = matte(0x5A3320, 0x3A1F12);
pub const PAPER: Material = matte(0xFBF6EA, 0xCFC5B0);
pub const COVER: Material = matte(0x2F7FD6, 0x1B4C8E).with(Decal::Emblem);
pub const WOOD: Material = matte(0xD79B5B, 0x91602F).with(Decal::Planks);
pub const STICK: Material = matte(0xB98452, 0x7A5430);
pub const BOARD: Material = matte(0xFBF6EA, 0xCFC5B0).with(Decal::Question);
pub const CONE: Material = shiny(0xF2637E, 0xA83049).with(Decal::Stripes);
pub const DECK: Material = matte(0x2FB5A0, 0x176B62);
pub const NIGHT: Material = matte(0x4666C8, 0x263B85);
pub const WOOL: Material = matte(0xF5F1EA, 0xBDB6AB);
pub const LEAF: Material = shiny(0x3FBF74, 0x1E7D4A);
pub const CAPE: Material = matte(0x2F6FDB, 0x173F8C);
pub const LENS: Material = Material {
    spec2: 0.6,
    ..toon(0x15161B, 0x08080B, [0.05, 1.0, 0.5, 0.0])
};
