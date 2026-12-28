use eframe::egui::{
    Align2, Color32, CursorIcon, FontId, Painter, Response, Role, Sense, Stroke, StrokeKind, Ui,
    Vec2, WidgetInfo,
};

use crate::ui::theme::{self, color};

pub fn text_button(ui: &mut Ui, text: &str, font: FontId, color: Color32, label: &str) -> Response {
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font, color);
    let size = Vec2::new(galley.size().x + 16.0, 30.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), label));
    if ui.is_rect_visible(rect) {
        if resp.hovered() {
            ui.painter().rect_filled(rect, 8, color::selected());
        }
        ui.painter()
            .galley(rect.center() - galley.size() / 2.0, galley, color);
    }
    resp.on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(label)
}

#[derive(Clone, Copy)]
enum Tone {
    Strong,
    Quiet,
    Accent,
    Danger,
}

struct Paint {
    fill: Color32,
    border: Color32,
    text: Color32,
}

impl Paint {
    fn plain(fill: Color32, text: Color32) -> Self {
        Self {
            fill,
            border: fill,
            text,
        }
    }
}

impl Tone {
    fn paint(self, enabled: bool, hovered: bool) -> Paint {
        let quiet = |fill, border, text| Paint { fill, border, text };
        let clear = Color32::TRANSPARENT;
        match self {
            Self::Quiet if !enabled => quiet(clear, color::border(), color::disabled()),
            Self::Quiet => {
                let tint = color::strong();
                let fill = tint.gamma_multiply(if hovered { 0.1 } else { 0.04 });
                quiet(fill, tint.gamma_multiply(0.12), color::text())
            }
            _ if !enabled => Paint::plain(color::selected(), color::disabled()),
            Self::Strong if hovered => Paint::plain(color::strong(), color::bg()),
            Self::Strong => Paint::plain(color::text(), color::bg()),
            Self::Accent if hovered => Paint::plain(color::accent_hover(), color::on_accent()),
            Self::Accent => Paint::plain(color::accent(), color::on_accent()),
            Self::Danger if hovered => Paint::plain(color::red().gamma_multiply(0.85), color::bg()),
            Self::Danger => Paint::plain(color::red(), color::bg()),
        }
    }
}

pub struct Button<'a> {
    text: &'a str,
    tone: Tone,
    enabled: bool,
    size: Option<Vec2>,
}

impl<'a> Button<'a> {
    fn new(text: &'a str, tone: Tone) -> Self {
        Self {
            text,
            tone,
            enabled: true,
            size: None,
        }
    }

    pub fn strong(text: &'a str) -> Self {
        Self::new(text, Tone::Strong)
    }

    pub fn quiet(text: &'a str) -> Self {
        Self::new(text, Tone::Quiet)
    }

    pub fn accent(text: &'a str) -> Self {
        Self::new(text, Tone::Accent)
    }

    pub fn danger(text: &'a str) -> Self {
        Self::new(text, Tone::Danger)
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    pub fn size(mut self, size: Vec2) -> Self {
        self.size = Some(size);
        self
    }

    pub fn show(self, ui: &mut Ui) -> Response {
        let font = theme::medium(13.0);
        let measure = |p: &Painter| p.layout_no_wrap(self.text.into(), font.clone(), color::text());
        let size = self
            .size
            .unwrap_or_else(|| Vec2::new(measure(ui.painter()).size().x + 28.0, 34.0));
        let sense = if self.enabled {
            Sense::click()
        } else {
            Sense::hover()
        };
        let (rect, resp) = ui.allocate_exact_size(size, sense);
        resp.widget_info(|| WidgetInfo::labeled(Role::Button, self.enabled, self.text));
        let paint = self.tone.paint(self.enabled, resp.hovered());
        let border = Stroke::new(1.0, paint.border);
        let round = (size.y * 0.27).round();
        let p = ui.painter();
        p.rect(rect, round, paint.fill, border, StrokeKind::Inside);
        let middle = rect.center();
        p.text(middle, Align2::CENTER_CENTER, self.text, font, paint.text);
        if self.enabled {
            resp.on_hover_cursor(CursorIcon::PointingHand)
        } else {
            resp
        }
    }
}
