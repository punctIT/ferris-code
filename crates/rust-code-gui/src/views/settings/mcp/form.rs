use eframe::egui::{Align, Label, Layout, Rect, RichText, Sense, Ui, UiBuilder, Vec2, pos2, vec2};

use crate::state::{Action, McpForm, McpPage, McpRow};
use crate::ui::icons::Icon;
use crate::ui::theme::{self, color};
use crate::ui::widgets::{self, IconButton, TextField, submitted};
use crate::views::ViewContext;
use crate::views::settings::controls::section;
use crate::views::settings::providers::note;

const LONGEST_NAME: usize = 40;
const NAME: f32 = 0.38;
const INSET: f32 = 8.0;
const KEPT: &str = if cfg!(windows) {
    "What you write here is kept in Windows Credential Manager, never in a file."
} else {
    "What you write here is kept in the password store of your system, never in a file."
};

pub(super) fn show(ui: &mut Ui, cx: &mut ViewContext<'_>, mut form: McpForm) {
    let before = form.clone();
    let mut enter = false;
    ui.add_space(8.0);
    let places = ["On this computer", "By link"];
    if let Some(picked) = widgets::choice(ui, "mcp-place", &places, usize::from(form.by_link)) {
        form.by_link = picked == 1;
        form.focus = true;
    }
    ui.add_space(6.0);
    if form.by_link {
        enter |= link(ui, &mut form);
    } else {
        enter |= command(ui, &mut form);
    }
    if !form.is_pasted() {
        section(ui, "name");
        let name = TextField::new("Name")
            .hint("A short name, such as github")
            .longest(LONGEST_NAME)
            .show(ui, &mut form.name);
        enter |= submitted(ui, &name);
        if form.by_link {
            enter |= key(ui, &mut form);
        }
        enter |= rows(ui, &mut form);
    }
    if form != before {
        form.problem = None;
    }
    ui.add_space(16.0);
    let leaves = buttons(ui, cx, &mut form, enter);
    if !leaves {
        cx.state.settings.mcp = McpPage::Form(form);
    }
}

fn command(ui: &mut Ui, form: &mut McpForm) -> bool {
    section(ui, "command");
    let field = TextField::new("Command")
        .hint("npx -y the-server")
        .font(theme::mono(13.0))
        .show(ui, &mut form.command);
    if std::mem::take(&mut form.focus) {
        field.request_focus();
    }
    note(
        ui,
        "The command that starts the server on your computer. You can also paste the JSON that its page gives for other apps.",
    );
    submitted(ui, &field)
}

fn link(ui: &mut Ui, form: &mut McpForm) -> bool {
    section(ui, "link");
    let field = TextField::new("Link")
        .hint("https://example.com/mcp")
        .font(theme::mono(13.0))
        .show(ui, &mut form.link);
    if std::mem::take(&mut form.focus) {
        field.request_focus();
    }
    note(
        ui,
        "A server that runs somewhere else. What the model asks its tools is sent there.",
    );
    submitted(ui, &field)
}

fn key(ui: &mut Ui, form: &mut McpForm) -> bool {
    section(ui, "key");
    let hint = if form.has_key {
        "Paste a new key to replace the saved one"
    } else {
        "Only if the server asks for one"
    };
    let key = TextField::new("Key")
        .hint(hint)
        .font(theme::mono(13.0))
        .password(!form.show_values)
        .reserved(34.0)
        .show(ui, &mut form.key);
    let at = key.rect.right_center() + vec2(26.0, 0.0);
    eye(ui, Rect::from_center_size(at, Vec2::splat(30.0)), form);
    submitted(ui, &key)
}

fn eye(ui: &mut Ui, area: Rect, form: &mut McpForm) {
    let (icon, label) = if form.show_values {
        (Icon::EyeOff, "Hide what I write")
    } else {
        (Icon::Eye, "Show what I write")
    };
    let button = IconButton::new(icon, label).size(30.0, 16.0);
    let mut spot = ui.new_child(UiBuilder::new().max_rect(area));
    if spot.add(button.color(color::muted())).clicked() {
        form.show_values = !form.show_values;
    }
}

fn rows(ui: &mut Ui, form: &mut McpForm) -> bool {
    let (title, name_hint, more) = if form.by_link {
        ("headers", "X-Name", "Add a header")
    } else {
        ("variables", "TOKEN", "Add a variable")
    };
    if !form.rows.is_empty() {
        section(ui, title);
    } else {
        ui.add_space(8.0);
    }
    let mut enter = false;
    let mut removed = None;
    let shown = form.show_values;
    for (i, row) in form.rows.iter_mut().enumerate() {
        ui.push_id(i, |ui| {
            let (rect, _) =
                ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::hover());
            let middle = rect.left() + rect.width() * NAME;
            let end = rect.right() - 38.0;
            let part = |from: f32, to: f32| {
                let area = Rect::from_min_max(pos2(from, rect.top()), pos2(to, rect.bottom()));
                UiBuilder::new().max_rect(area)
            };
            let name = TextField::new("Its name")
                .hint(name_hint)
                .font(theme::mono(13.0))
                .show(
                    &mut ui.new_child(part(rect.left(), middle - 8.0)),
                    &mut row.name,
                );
            let hint = if row.saved {
                "Saved. Write here to replace it"
            } else {
                "Its value"
            };
            let value = TextField::new("Its value")
                .hint(hint)
                .font(theme::mono(13.0))
                .password(!shown)
                .show(&mut ui.new_child(part(middle, end)), &mut row.value);
            enter |= submitted(ui, &name) | submitted(ui, &value);
            let area = Rect::from_center_size(
                pos2(rect.right() - 15.0, rect.center().y),
                Vec2::splat(30.0),
            );
            let button = IconButton::new(Icon::Close, "Remove this line").size(30.0, 14.0);
            let mut spot = ui.new_child(UiBuilder::new().max_rect(area));
            if spot.add(button.color(color::muted())).clicked() {
                removed = Some(i);
            }
        });
    }
    if let Some(removed) = removed {
        form.rows.remove(removed);
    }
    let size = vec2(ui.available_width(), 30.0);
    let (line, _) = ui.allocate_exact_size(size, Sense::hover());
    let line = line.translate(vec2(-INSET, 0.0));
    let mut spot = ui.new_child(UiBuilder::new().max_rect(line));
    let font = theme::medium(13.0);
    if widgets::text_button(&mut spot, more, font, color::accent_text(), more).clicked() {
        form.rows.push(McpRow::default());
    }
    if !form.rows.is_empty() || form.by_link {
        note(ui, KEPT);
    }
    enter
}

fn buttons(ui: &mut Ui, cx: &mut ViewContext<'_>, form: &mut McpForm, enter: bool) -> bool {
    let mut leaves = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        let ready = form.is_ready();
        let label = match &form.instead_of {
            Some(_) => "Save",
            None => "Add",
        };
        let save = widgets::Button::strong(label).enabled(ready).show(ui);
        if (save.clicked() || enter) && ready {
            form.waiting = true;
            form.problem = None;
            cx.act(Action::SaveMcpServer(form.draft()));
        }
        if widgets::Button::quiet("Cancel").show(ui).clicked() {
            leaves = true;
            cx.state.settings.mcp = match form.instead_of.take() {
                Some(name) => McpPage::Server(name),
                None => McpPage::List,
            };
        }
        if let Some(problem) = &form.problem {
            ui.add_space(6.0);
            let problem = RichText::new(problem).font(theme::sans(13.0));
            let area = ui.available_size();
            ui.allocate_ui_with_layout(area, Layout::left_to_right(Align::Center), |ui| {
                ui.add(Label::new(problem.color(color::red())).wrap());
            });
        }
    });
    leaves
}
