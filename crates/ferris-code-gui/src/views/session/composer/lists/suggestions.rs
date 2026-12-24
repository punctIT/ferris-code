use eframe::egui::{
    Align2, Area, CursorIcon, Id, Key, Modifiers, Order, Pos2, Rect, Response, Role, ScrollArea,
    Sense, Ui, Vec2, WidgetInfo, pos2, vec2,
};

use common::Origin;

use crate::state::composer::suggestions::{Entry, Typed};
use crate::state::{Action, Pick};
use crate::ui::icons::{self, Icon};
use crate::ui::surfaces::glass;
use crate::ui::theme::{self, color};
use crate::ui::widgets::keys::pressed_exactly;
use crate::ui::{motion, widgets};
use crate::views::ViewContext;
use crate::views::shared::agents::abilities;

const ROW: f32 = 36.0;
const MOST_ROWS: f32 = 8.5;
const FEWEST_ROWS: f32 = 3.5;
const GAP: f32 = 8.0;
const PAD: f32 = 12.0;
const FRAME: f32 = 12.0;
const ICON: f32 = 16.0;

pub(in crate::views::session::composer) fn entries<'a>(
    cx: &mut ViewContext<'a>,
    focused: bool,
    cursor: Option<usize>,
) -> Vec<Entry<'a>> {
    let store = cx.store;
    let composer = &mut cx.state.composer;
    let Some(typed) = Typed::at(&composer.text, cursor).filter(|_| focused) else {
        composer.suggestions.close();
        return Vec::new();
    };
    let prompts = store.prompts(cx.state.folder(store));
    let found = Entry::matching(prompts, cx.state.scope(cx.store), &typed);
    let list = &mut cx.state.composer.suggestions;
    if list.follow(&typed, found.len()) {
        cx.act(Action::ReadPrompts);
    }
    found
}

pub(in crate::views::session::composer) fn keys(
    ui: &Ui,
    cx: &mut ViewContext<'_>,
    entries: &[Entry<'_>],
) {
    let list = &mut cx.state.composer.suggestions;
    if !list.open {
        return;
    }
    let pressed = |key| pressed_exactly(ui, Modifiers::NONE, key);
    for (key, forward) in [(Key::ArrowDown, true), (Key::ArrowUp, false)] {
        if pressed(key) {
            list.step(forward, entries.len());
        }
    }
    if pressed(Key::Escape) {
        list.dismiss();
        return;
    }
    let (tab, enter) = (pressed(Key::Tab), pressed(Key::Enter));
    if let Some(entry) = entries.get(list.selected).filter(|_| tab || enter) {
        pick(cx, *entry, enter);
    }
}

fn pick(cx: &mut ViewContext<'_>, entry: Entry<'_>, start: bool) {
    let composer = &mut cx.state.composer;
    composer.suggestions.close();
    match entry {
        Entry::App(command) if command.hint().is_some() => {
            composer.text = format!("/{} ", command.name());
            composer.suggestions.cursor = Some(composer.text.chars().count());
        }
        Entry::App(command) => {
            composer.text.clear();
            cx.act(Action::Run(command));
        }
        Entry::Skill(skill) if start && skill.hint.is_none() => {
            composer.text = format!("/{}", skill.name);
            cx.act(Action::Send);
        }
        Entry::Skill(skill) => {
            composer.text = format!("/{} ", skill.name);
            composer.suggestions.cursor = Some(composer.text.chars().count());
        }
        Entry::Agent(agent) => {
            let known = &cx.store.prompts(cx.state.folder(cx.store)).agents;
            let composer = &mut cx.state.composer;
            composer.name_agent(agent.kind.name(), known);
        }
        Entry::ChooseFolder => cx.act(Action::Browse(Pick::Workspace)),
    }
}

pub(in crate::views::session::composer) fn list(
    ui: &Ui,
    cx: &mut ViewContext<'_>,
    entries: &[Entry<'_>],
    composer: Rect,
    down: bool,
) {
    let id = Id::unique("suggestions");
    let open = cx.state.composer.suggestions.open;
    let t = motion::openness(ui.ctx(), id, open, cx.state.reduce_motion);
    if !open || entries.is_empty() {
        return;
    }
    let screen = ui.ctx().content_rect();
    let room = if down {
        screen.bottom() - composer.bottom()
    } else {
        composer.top() - screen.top()
    };
    let rows = (entries.len() as f32).min(MOST_ROWS);
    let room = (room - 2.0 * GAP - FRAME).max(FEWEST_ROWS * ROW);
    let height = (rows * ROW).min(room);
    let slide = 6.0 * (1.0 - t);
    let (pivot, at) = if down {
        let at = composer.left_bottom() + vec2(0.0, GAP - slide);
        (Align2::LEFT_TOP, at)
    } else {
        let at = composer.left_top() - vec2(0.0, GAP - slide);
        (Align2::LEFT_BOTTOM, at)
    };
    let area = Area::new(id).order(Order::Foreground);
    let area = area.pivot(pivot).fixed_pos(at);
    let picked = area.show(ui.ctx(), |ui| {
        ui.multiply_opacity(t);
        glass::menu()
            .show(ui, |ui| {
                ui.set_width(composer.width() - FRAME);
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                rows_of(ui, cx, entries, height)
            })
            .inner
    });
    if let Some(entry) = picked.inner {
        pick(cx, entry, true);
    }
}

fn rows_of<'a>(
    ui: &mut Ui,
    cx: &mut ViewContext<'_>,
    entries: &[Entry<'a>],
    height: f32,
) -> Option<Entry<'a>> {
    let only_plans = cx.choice().mode.only_plans();
    let list = &mut cx.state.composer.suggestions;
    let changed = Id::unique("suggestions-selected");
    let last = ui.data_mut(|data| {
        let last = data.get_temp::<usize>(changed);
        data.insert_temp(changed, list.selected);
        last
    });
    let moved = ui.input(|i| i.pointer.delta() != Vec2::ZERO);
    let mut picked = None;
    ScrollArea::vertical()
        .id_salt("suggestion-rows")
        .min_scrolled_height(height)
        .max_height(height)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            for (i, entry) in entries.iter().enumerate() {
                let row = row(ui, entry, i == list.selected, only_plans);
                if row.hovered() && moved {
                    list.selected = i;
                } else if i == list.selected && last != Some(i) {
                    row.scroll_to_me(None);
                }
                if row.clicked() {
                    picked = Some(*entry);
                }
            }
        });
    picked
}

fn row(ui: &mut Ui, entry: &Entry<'_>, selected: bool, only_plans: bool) -> Response {
    let (rect, row) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::click());
    let label = format!("{}: {}", entry.shown(), entry.description());
    row.widget_info(|| WidgetInfo::selected(Role::ListBoxOption, true, selected, &label));
    if !ui.is_rect_visible(rect) {
        return row;
    }
    let p = ui.painter();
    if selected {
        p.rect_filled(rect, 8, color::selected());
    }
    let cy = rect.center().y;
    let side = match entry {
        Entry::App(_) | Entry::ChooseFolder => "",
        Entry::Agent(agent) if only_plans => abilities(agent.can.only_looking()),
        Entry::Agent(agent) => abilities(agent.can),
        Entry::Skill(skill) => match skill.origin {
            Origin::Project => "project",
            Origin::Personal => "personal",
            Origin::BuiltIn => "built in",
        },
    };
    let mut right = rect.right() - PAD;
    if !side.is_empty() {
        let at = pos2(right, cy);
        let font = theme::mono(11.5);
        let drawn = p.text(at, Align2::RIGHT_CENTER, side, font, color::muted());
        right = drawn.left() - PAD;
    }
    let mut left = rect.left() + PAD;
    if matches!(entry, Entry::ChooseFolder) {
        let tint = if selected {
            color::accent_text()
        } else {
            color::muted()
        };
        let area = Rect::from_center_size(pos2(left + ICON / 2.0, cy), Vec2::splat(ICON));
        icons::paint(p, area, Icon::Folder, tint);
        left = area.right() + PAD - 2.0;
    }
    let mut write = |text: &str, font, tint, most: f32| {
        let width = most.min(right - left);
        if width > 24.0 {
            let text = widgets::truncated(p, text, font, tint, width);
            let size = text.size();
            p.galley(Pos2::new(left, cy - size.y / 2.0), text, tint);
            left += size.x + PAD;
        }
    };
    let name = if selected {
        color::accent_text()
    } else {
        color::text()
    };
    let half = rect.width() / 2.0;
    write(&entry.shown(), theme::mono(13.5), name, half);
    if let Some(hint) = entry.hint() {
        write(hint, theme::mono(12.0), color::muted(), half / 2.0);
    }
    let words = entry.description();
    write(words, theme::sans(13.0), color::secondary(), f32::INFINITY);
    row.on_hover_cursor(CursorIcon::PointingHand)
}
