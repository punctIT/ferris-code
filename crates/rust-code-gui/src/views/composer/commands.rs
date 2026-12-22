use eframe::egui::{
    Align2, Area, CursorIcon, Id, Key, Modifiers, Order, Pos2, Rect, Response, Role, ScrollArea,
    Sense, Ui, Vec2, WidgetInfo, pos2, vec2,
};

use common::SkillOrigin;

use crate::state::Action;
use crate::state::commands::{Entry, typed_name};
use crate::ui::motion;
use crate::ui::theme::{self, color};
use crate::ui::widgets;
use crate::views::ViewContext;

const ROW: f32 = 36.0;
const MOST_ROWS: f32 = 8.5;
const FEWEST_ROWS: f32 = 3.5;
const GAP: f32 = 8.0;
const PAD: f32 = 12.0;
const FRAME: f32 = 12.0;

pub(super) fn entries<'a>(cx: &mut ViewContext<'a>, focused: bool) -> Vec<Entry<'a>> {
    let store = cx.store;
    let composer = &mut cx.state.composer;
    let name = typed_name(&composer.text).filter(|_| focused);
    let Some(name) = name.map(str::to_owned) else {
        composer.commands.close();
        return Vec::new();
    };
    let skills = store.skills(cx.state.folder(store));
    let found = Entry::matching(skills, cx.state.scope(), &name);
    let composer = &mut cx.state.composer;
    if composer.commands.follow(&composer.text, found.len()) {
        cx.act(Action::ReadSkills);
    }
    found
}

pub(super) fn keys(ui: &Ui, cx: &mut ViewContext<'_>, entries: &[Entry<'_>]) {
    let list = &mut cx.state.composer.commands;
    if !list.open {
        return;
    }
    let pressed = |key| ui.input_mut(|i| i.consume_key(Modifiers::NONE, key));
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
    composer.commands.close();
    match entry {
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
            composer.commands.completed = true;
        }
    }
}

pub(super) fn list(
    ui: &Ui,
    cx: &mut ViewContext<'_>,
    entries: &[Entry<'_>],
    composer: Rect,
    down: bool,
) {
    let id = Id::unique("command-list");
    let open = cx.state.composer.commands.open;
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
        widgets::popup_frame()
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
    let list = &mut cx.state.composer.commands;
    let changed = Id::unique("command-list-selected");
    let last = ui.data_mut(|data| {
        let last = data.get_temp::<usize>(changed);
        data.insert_temp(changed, list.selected);
        last
    });
    let moved = ui.input(|i| i.pointer.delta() != Vec2::ZERO);
    let mut picked = None;
    ScrollArea::vertical()
        .id_salt("command-rows")
        .min_scrolled_height(height)
        .max_height(height)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            for (i, entry) in entries.iter().enumerate() {
                let row = row(ui, entry, i == list.selected);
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

fn row(ui: &mut Ui, entry: &Entry<'_>, selected: bool) -> Response {
    let (rect, row) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::click());
    let label = format!("/{}: {}", entry.name(), entry.description());
    row.widget_info(|| WidgetInfo::selected(Role::ListBoxOption, true, selected, &label));
    if !ui.is_rect_visible(rect) {
        return row;
    }
    let p = ui.painter();
    if selected {
        p.rect_filled(rect, 8, color::selected());
    }
    let cy = rect.center().y;
    let origin = match entry {
        Entry::App(_) => "",
        Entry::Skill(skill) => match skill.origin {
            SkillOrigin::Project => "project",
            SkillOrigin::Personal => "personal",
        },
    };
    let mut right = rect.right() - PAD;
    if !origin.is_empty() {
        let at = pos2(right, cy);
        let font = theme::mono(11.5);
        let drawn = p.text(at, Align2::RIGHT_CENTER, origin, font, color::muted());
        right = drawn.left() - PAD;
    }
    let mut left = rect.left() + PAD;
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
    write(&format!("/{}", entry.name()), theme::mono(13.5), name, half);
    if let Some(hint) = entry.hint() {
        write(hint, theme::mono(12.0), color::muted(), half / 2.0);
    }
    let words = entry.description();
    write(words, theme::sans(13.0), color::secondary(), f32::INFINITY);
    row.on_hover_cursor(CursorIcon::PointingHand)
}
