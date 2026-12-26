use windows::Win32::Graphics::Direct2D::Common::{
    D2D_RECT_F, D2D_SIZE_U, D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_COLOR_F, D2D1_GRADIENT_STOP,
    D2D1_PIXEL_FORMAT,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, D2D1_BITMAP_PROPERTIES, D2D1_DRAW_TEXT_OPTIONS_CLIP,
    D2D1_EXTEND_MODE_CLAMP, D2D1_GAMMA_2_2, D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES,
    D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES, D2D1_ROUNDED_RECT, D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE,
    ID2D1Bitmap, ID2D1Brush, ID2D1RenderTarget, ID2D1SolidColorBrush,
};
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FACTORY_TYPE_SHARED, DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL,
    DWRITE_FONT_WEIGHT, DWRITE_TEXT_METRICS, DWriteCreateFactory, IDWriteFactory,
    IDWriteTextLayout,
};
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::core::{Result, w};
use windows_numerics::{Matrix3x2, Vector2};

use crate::windows::setup::window::art::{Art, Picture};
use crate::windows::setup::window::ferris::Sprite;
use crate::windows::setup::window::shapes::{Color, Rect};

const NO_LIMIT: f32 = 10_000.0;
const USUAL_DPI: f32 = 96.0;

#[derive(Debug, Clone, Copy)]
pub struct Font {
    pub size: f32,
    pub weight: i32,
}

pub struct Fonts(IDWriteFactory);

pub struct Words {
    layout: IDWriteTextLayout,
    pub size: [f32; 2],
}

pub struct Canvas {
    target: ID2D1RenderTarget,
    ink: ID2D1SolidColorBrush,
    beach: ID2D1Bitmap,
    ferris: ID2D1Bitmap,
}

impl Fonts {
    pub fn new() -> Result<Self> {
        unsafe { DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED).map(Self) }
    }

    pub fn words(&self, text: &str, font: Font, widest: Option<f32>) -> Result<Words> {
        let text: Vec<u16> = text.encode_utf16().collect();
        let mut metrics = DWRITE_TEXT_METRICS::default();
        unsafe {
            let format = self.0.CreateTextFormat(
                w!("Segoe UI"),
                None,
                DWRITE_FONT_WEIGHT(font.weight),
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                font.size,
                w!("en-us"),
            )?;
            let widest = widest.unwrap_or(NO_LIMIT);
            let layout = self.0.CreateTextLayout(&text, &format, widest, NO_LIMIT)?;
            layout.GetMetrics(&mut metrics)?;
            Ok(Words {
                layout,
                size: [metrics.width, metrics.height],
            })
        }
    }
}

impl Canvas {
    pub fn new(target: ID2D1RenderTarget, art: &Art) -> Result<Self> {
        unsafe {
            target.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            Ok(Self {
                ink: target.CreateSolidColorBrush(&color(Color::new(0)), None)?,
                beach: bitmap(&target, &art.beach)?,
                ferris: bitmap(&target, &art.ferris)?,
                target,
            })
        }
    }

    pub fn draw(&self, picture: impl FnOnce(&Self)) -> Result<()> {
        unsafe {
            self.target.BeginDraw();
            picture(self);
            self.target.EndDraw(None, None)
        }
    }

    pub fn beach(&self, at: Rect) {
        let mode = D2D1_BITMAP_INTERPOLATION_MODE_LINEAR;
        let at = &edges(at);
        unsafe {
            self.target
                .DrawBitmap(&self.beach, Some(at), 1.0, mode, None)
        };
    }

    pub fn ferris(&self, sprite: &Sprite) {
        let mode = D2D1_BITMAP_INTERPOLATION_MODE_LINEAR;
        let (from, to) = (&edges(sprite.from), &edges(sprite.to));
        let center = sprite.to.center()[0];
        let turned = Matrix3x2 {
            M11: -1.0,
            M31: 2.0 * center,
            ..Matrix3x2::identity()
        };
        unsafe {
            if sprite.is_mirrored {
                self.target.SetTransform(&turned);
            }
            let picture = &self.ferris;
            self.target
                .DrawBitmap(picture, Some(to), sprite.opacity, mode, Some(from));
            self.target.SetTransform(&Matrix3x2::identity());
        }
    }

    pub fn fill(&self, at: Rect, round: f32, ink: Color) {
        unsafe {
            self.ink.SetColor(&color(ink));
            let shape = rounded(at, round);
            self.target.FillRoundedRectangle(&shape, &self.ink);
        }
    }

    pub fn outline(&self, at: Rect, round: f32, thick: f32, ink: Color) {
        unsafe {
            self.ink.SetColor(&color(ink));
            let shape = rounded(at, round);
            self.target
                .DrawRoundedRectangle(&shape, &self.ink, thick, None);
        }
    }

    pub fn line(&self, from: [f32; 2], to: [f32; 2], thick: f32, ink: Color) {
        unsafe {
            self.ink.SetColor(&color(ink));
            self.target
                .DrawLine(point(from), point(to), &self.ink, thick, None);
        }
    }

    pub fn words(&self, words: &Words, at: [f32; 2], ink: Color) {
        unsafe {
            self.ink.SetColor(&color(ink));
            let how = D2D1_DRAW_TEXT_OPTIONS_CLIP;
            self.target
                .DrawTextLayout(point(at), &words.layout, &self.ink, how);
        }
    }

    pub fn shade(&self, at: Rect, from: [f32; 2], to: [f32; 2], ink: Color) -> Result<()> {
        let brush = unsafe {
            let how = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
                startPoint: point(from),
                endPoint: point(to),
            };
            let stops = self.fading(ink)?;
            self.target.CreateLinearGradientBrush(&how, None, &stops)?
        };
        self.cover(at, &brush.into());
        Ok(())
    }

    pub fn glow(&self, center: [f32; 2], reach: f32, ink: Color) -> Result<()> {
        let brush = unsafe {
            let how = D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES {
                center: point(center),
                radiusX: reach,
                radiusY: reach,
                ..Default::default()
            };
            let stops = self.fading(ink)?;
            self.target.CreateRadialGradientBrush(&how, None, &stops)?
        };
        let corner = [center[0] - reach, center[1] - reach];
        let around = Rect::new(corner[0], corner[1], 2.0 * reach, 2.0 * reach);
        self.cover(around, &brush.into());
        Ok(())
    }

    fn cover(&self, at: Rect, brush: &ID2D1Brush) {
        unsafe { self.target.FillRectangle(&edges(at), brush) };
    }

    fn fading(
        &self,
        ink: Color,
    ) -> Result<windows::Win32::Graphics::Direct2D::ID2D1GradientStopCollection> {
        let stop = |position, by| D2D1_GRADIENT_STOP {
            position,
            color: color(ink.faded(by)),
        };
        let stops = [stop(0.0, 1.0), stop(0.5, 0.42), stop(1.0, 0.0)];
        let (gamma, extend) = (D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP);
        unsafe {
            self.target
                .CreateGradientStopCollection(&stops, gamma, extend)
        }
    }
}

fn bitmap(target: &ID2D1RenderTarget, picture: &Picture) -> Result<ID2D1Bitmap> {
    let [width, height] = picture.size;
    let how = D2D1_BITMAP_PROPERTIES {
        pixelFormat: D2D1_PIXEL_FORMAT {
            format: DXGI_FORMAT_B8G8R8A8_UNORM,
            alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
        },
        dpiX: USUAL_DPI,
        dpiY: USUAL_DPI,
    };
    let pixels = picture.pixels.as_ptr().cast();
    let size = D2D_SIZE_U { width, height };
    unsafe { target.CreateBitmap(size, Some(pixels), 4 * width, &how) }
}

fn color(Color { rgb, opacity }: Color) -> D2D1_COLOR_F {
    let part = |shift: u32| (rgb >> shift & 0xFF) as f32 / 255.0;
    D2D1_COLOR_F {
        r: part(16),
        g: part(8),
        b: part(0),
        a: opacity,
    }
}

fn point([x, y]: [f32; 2]) -> Vector2 {
    Vector2 { X: x, Y: y }
}

fn edges(at: Rect) -> D2D_RECT_F {
    D2D_RECT_F {
        left: at.left,
        top: at.top,
        right: at.left + at.width,
        bottom: at.top + at.height,
    }
}

fn rounded(at: Rect, round: f32) -> D2D1_ROUNDED_RECT {
    D2D1_ROUNDED_RECT {
        rect: edges(at),
        radiusX: round,
        radiusY: round,
    }
}
