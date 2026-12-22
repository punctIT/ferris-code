use eframe::egui::{CursorIcon, Role, Ui, WidgetInfo};

use common::Thinking;

use crate::state::Action;
use crate::ui::icons::Icon;
use crate::ui::theme::color;
use crate::ui::widgets::IconButton;
use crate::views::ViewContext;

pub(super) fn thinking(ui: &mut Ui, cx: &mut ViewContext<'_>) {
    let model = cx.store.model(&cx.state.composer.model);
    let can = model.map_or(Thinking::Never, |model| model.thinking);
    let (on, explained) = match (can, cx.state.composer.without_thinking) {
        (Thinking::Never, _) => return,
        (Thinking::Always, _) => (true, "This model always thinks before it answers"),
        (Thinking::Optional, false) => (true, "Thinks before it answers. Click to turn it off"),
        (Thinking::Optional, true) => (false, "Answers right away. Click to let it think first"),
    };
    let icon = if on { Icon::ThoughtLit } else { Icon::Thought };
    let bulb = IconButton::new(icon, explained)
        .size(30.0, 17.0)
        .color(color::muted())
        .active(on);
    let bulb = ui.add(bulb);
    let optional = can == Thinking::Optional;
    bulb.widget_info(|| WidgetInfo::selected(Role::CheckBox, optional, on, "Thinking"));
    if !optional {
        bulb.on_hover_cursor(CursorIcon::Default);
    } else if bulb.clicked() {
        cx.act(Action::SetThinking(!on));
    }
}
