pub const WIDTH: f32 = 600.0;
pub const HEIGHT: f32 = 428.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub left: f32,
    pub top: f32,
    pub width: f32,
    pub height: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color {
    pub rgb: u32,
    pub opacity: f32,
}

impl Rect {
    pub const fn new(left: f32, top: f32, width: f32, height: f32) -> Self {
        Self {
            left,
            top,
            width,
            height,
        }
    }

    pub fn contains(&self, [x, y]: [f32; 2]) -> bool {
        let across = self.left..self.left + self.width;
        let down = self.top..self.top + self.height;
        across.contains(&x) && down.contains(&y)
    }

    pub fn grown(&self, by: f32) -> Self {
        let (width, height) = (self.width + 2.0 * by, self.height + 2.0 * by);
        Self::new(self.left - by, self.top - by, width, height)
    }

    pub fn moved(&self, down: f32) -> Self {
        Self {
            top: self.top + down,
            ..*self
        }
    }

    pub fn center(&self) -> [f32; 2] {
        [self.left + 0.5 * self.width, self.top + 0.5 * self.height]
    }
}

impl Color {
    pub const fn new(rgb: u32) -> Self {
        Self { rgb, opacity: 1.0 }
    }

    pub const fn faded(self, by: f32) -> Self {
        Self {
            opacity: self.opacity * by,
            ..self
        }
    }
}
