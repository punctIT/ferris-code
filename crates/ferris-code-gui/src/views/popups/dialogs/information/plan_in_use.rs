use eframe::egui::{Ui, Vec2};

use crate::ui::icons::Icon;
use crate::ui::theme::color;
use crate::ui::widgets::Button;
use crate::views::popups::dialogs::{Choice, heading, meaning};

pub(in crate::views::popups::dialogs) fn show(ui: &mut Ui, name: &str) -> Option<Choice> {
    let title = format!("You're using your {name} plan");
    heading(ui, Icon::Check, color::accent(), &title);
    ui.add_space(8.0);
    let what = format!(
        "What ferris-code does with a {name} model counts toward the limits of your plan. You can turn it off or sign out in Settings, under Providers."
    );
    meaning(ui, &what);
    ui.add_space(24.0);
    let size = Vec2::new(ui.available_width(), 40.0);
    let closed = Button::strong("Got it").size(size).show(ui).clicked();
    closed.then_some(Choice::Cancel)
}
