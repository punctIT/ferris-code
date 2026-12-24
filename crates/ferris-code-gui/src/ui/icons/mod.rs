mod drawings;
mod pen;

use std::f32::consts::FRAC_PI_2;

use eframe::egui::emath::Rot2;
use eframe::egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, pos2, vec2};

use crate::ui::icons::pen::Pen;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Menu,
    Sidebar,
    PanelRight,
    Back,
    Forward,
    ChevronDown,
    ChevronRight,
    Chat,
    Code,
    FileCode,
    Plus,
    Search,
    Folder,
    Dots,
    Settings,
    Branch,
    Diff,
    Terminal,
    Copy,
    Retry,
    Undo,
    Check,
    ArrowUp,
    Stop,
    Close,
    List,
    Palette,
    Key,
    Keyboard,
    Info,
    Eye,
    EyeOff,
    File,
    Image,
    Pencil,
    Shield,
    Pin,
    Trash,
    Skill,
    Usage,
    Thought,
    ThoughtLit,
    At,
    Plug,
    Globe,
    Outside,
    Screen,
    Tablet,
    Phone,
    Around,
    ArrowDown,
    Save,
    Bold,
    AlignLeft,
    AlignCenter,
    AlignRight,
    Play,
    Minus,
    Fit,
    Grow,
    Shrink,
    Bolt,
}

impl Icon {
    fn stroke_width(self) -> f32 {
        match self {
            Self::ChevronDown | Self::ChevronRight | Self::Check => 2.4,
            Self::ArrowUp | Self::ArrowDown => 2.5,
            Self::Plus => 2.0,
            Self::Back | Self::Forward => 1.9,
            Self::Settings => 1.7,
            _ => 1.8,
        }
    }
}

pub fn paint(painter: &Painter, rect: Rect, icon: Icon, color: Color32) {
    let side = rect.width().min(rect.height());
    let scale = side / 24.0;
    let pen = Pen {
        painter,
        origin: rect.center() - vec2(12.0, 12.0) * scale,
        scale,
        stroke: Stroke::new((icon.stroke_width() * scale).max(1.0), color),
        color,
    };
    pen.draw(icon);
}

pub fn chevron(painter: &Painter, rect: Rect, openness: f32, color: Color32) {
    let middle = rect.center();
    let scale = rect.width().min(rect.height()) / 24.0;
    let turn = Rot2::from_angle(openness * FRAC_PI_2);
    let points = [(-3.0, -6.0), (3.0, 0.0), (-3.0, 6.0)];
    let points = points.map(|(x, y)| middle + turn * (vec2(x, y) * scale));
    let width = Icon::ChevronRight.stroke_width() * scale;
    let stroke = Stroke::new(width.max(1.0), color);
    painter.add(Shape::line(points.to_vec(), stroke));
}

pub fn grid_point(rect: Rect, x: f32, y: f32) -> Pos2 {
    let side = rect.width().min(rect.height());
    rect.center() + (pos2(x, y) - pos2(12.0, 12.0)) * (side / 24.0)
}
