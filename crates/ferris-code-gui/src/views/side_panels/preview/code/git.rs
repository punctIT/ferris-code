use std::sync::Arc;

use eframe::egui::{
    Align, Align2, Color32, CursorIcon, Galley, Id, Layout, Painter, Popup, Rect, RectAlign, Role,
    ScrollArea, Sense, Stroke, StrokeKind, Ui, UiBuilder, Vec2, WidgetInfo, pos2, vec2,
};

use common::{GitChange, GitFile, GitState, GitWork};

use crate::state::store::{OpenSession, Store};
use crate::state::{Action, GitDesk};
use crate::ui::icons::{self, Icon};
use crate::ui::theme::{self, color};
use crate::ui::widgets::{self, Button, MenuRow, TextField};
use crate::views::ViewContext;
use crate::views::side_panels::preview::{HEADER, SIDE, loading, note, right_text};

const ROW: f32 = 32.0;
const BOX: f32 = 16.0;
const GAP: f32 = 8.0;
const FIELD: f32 = 40.0;
const BUTTON: f32 = 34.0;
const LEAST_LIST: f32 = 64.0;

pub(in crate::views::side_panels::preview) fn git(
    ui: &mut Ui,
    cx: &mut ViewContext<'_>,
    open: &OpenSession,
) {
    let store: &Store = cx.store;
    let Some(workspace) = &open.summary.workspace else {
        note(ui, "None");
        return;
    };
    let folder = &workspace.folder;
    let state = match store.git.get(folder) {
        None => return loading(ui, cx),
        Some(Err(problem)) => return note(ui, problem),
        Some(Ok(None)) => return note(ui, "None"),
        Some(Ok(Some(state))) => state,
    };
    top(ui, cx, folder, state);
    let desk = cx.state.git.entry(folder.clone()).or_default();
    let told = told(ui, desk);
    let told_height = told.as_ref().map_or(0.0, |(text, _)| text.size().y + GAP);
    let foot = GAP + told_height + FIELD + GAP + BUTTON + GAP;
    let list = vec2(
        ui.available_width(),
        (ui.available_height() - foot).max(LEAST_LIST),
    );
    let (list, _) = ui.allocate_exact_size(list, Sense::hover());
    files(
        &mut ui.new_child(UiBuilder::new().max_rect(list)),
        cx,
        folder,
        state,
    );
    let line = Stroke::new(1.0, color::border());
    ui.painter().hline(list.x_range(), list.bottom(), line);
    ui.add_space(GAP);
    if let Some((text, ink)) = told {
        let size = vec2(ui.available_width(), text.size().y + GAP);
        let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
        let at = rect.min + vec2(SIDE, 0.0);
        if cx.state.git[folder].working.is_some() {
            let middle = pos2(at.x + 7.0, at.y + text.size().y / 2.0);
            widgets::spinner(ui.painter(), middle, 5.5, cx.time, cx.state.reduce_motion);
        }
        ui.painter().galley(at, text, ink);
    }
    work(ui, cx, folder, state);
}

fn told(ui: &Ui, desk: &GitDesk) -> Option<(Arc<Galley>, Color32)> {
    let (text, ink) = match (desk.doing(), &desk.told) {
        (Some(doing), _) => (format!("      {doing}"), color::muted()),
        (None, Some(Ok(told))) => (told.clone(), color::secondary()),
        (None, Some(Err(problem))) => (problem.clone(), color::red()),
        (None, None) => return None,
    };
    let width = ui.available_width() - 2.0 * SIDE;
    let text = ui.painter().layout(text, theme::sans(13.0), ink, width);
    Some((text, ink))
}

fn top(ui: &mut Ui, cx: &mut ViewContext<'_>, folder: &str, state: &GitState) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), HEADER), Sense::hover());
    let middle = rect.center().y;
    let added: u32 = state.files.iter().map(|file| file.added).sum();
    let removed: u32 = state.files.iter().map(|file| file.removed).sum();
    let mut right = rect.right() - 8.0;
    right = right_text(ui, right, middle, &format!("-{removed}"), color::red()) - 6.0;
    right = right_text(ui, right, middle, &format!("+{added}"), color::green()) - 12.0;
    if state.to_pull > 0 {
        let behind = format!("{} behind", state.to_pull);
        right = right_text(ui, right, middle, &behind, color::muted()) - 12.0;
    }
    let place = Rect::from_min_max(
        pos2(rect.left() + SIDE, rect.top()),
        pos2(right, rect.bottom()),
    );
    let place = UiBuilder::new()
        .max_rect(place)
        .layout(Layout::left_to_right(Align::Center));
    let ui = &mut ui.new_child(place);
    let id = Id::unique("git-branch-menu");
    let shown = Popup::is_id_open(ui.ctx(), id);
    let name = state.branch.as_deref().unwrap_or("no branch");
    let label = format!("Branch: {name}");
    let button = widgets::chip(ui, Icon::Branch, name, &label, shown, ui.available_width());
    widgets::dropdown(&button, id, RectAlign::BOTTOM_START, 280.0, |ui| {
        branches(ui, cx, folder, state);
    });
}

fn branches(ui: &mut Ui, cx: &mut ViewContext<'_>, folder: &str, state: &GitState) {
    let make = 68.0;
    let desk = cx.state.git.entry(folder.to_owned()).or_default();
    let free = desk.working.is_none();
    widgets::menu_label(ui, "new branch");
    let wanted = ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = GAP;
        let width = ui.available_width() - make - GAP;
        let field = ui.allocate_ui(vec2(width, BUTTON), |ui| {
            let field = TextField::new("Name of the new branch").hint("name");
            field
                .font(theme::mono(12.5))
                .height(BUTTON)
                .show(ui, &mut desk.new_branch)
        });
        let named = free && !desk.new_branch.trim().is_empty();
        let button = Button::quiet("Make")
            .enabled(named)
            .size(vec2(make, BUTTON));
        let clicked = button.show(ui).clicked();
        named && (clicked || widgets::submitted(ui, &field.inner))
    });
    if wanted.inner {
        let work = GitWork::StartBranch(desk.new_branch.trim().to_owned());
        cx.act(Action::WorkInGit(folder.to_owned(), work));
        ui.close();
    }
    if state.branches.is_empty() {
        return;
    }
    widgets::menu_divider(ui);
    widgets::menu_label(ui, "switch to");
    widgets::menu_list(ui, |ui| {
        for branch in &state.branches {
            let current = state.branch.as_ref() == Some(branch);
            let row = MenuRow::new(branch)
                .icon(Icon::Branch, color::secondary())
                .selected(current)
                .enabled(free);
            if row.show(ui).clicked() {
                if !current {
                    let work = GitWork::SwitchTo(branch.clone());
                    cx.act(Action::WorkInGit(folder.to_owned(), work));
                }
                ui.close();
            }
        }
    });
}

fn files(ui: &mut Ui, cx: &mut ViewContext<'_>, folder: &str, state: &GitState) {
    if state.files.is_empty() {
        note(ui, "None");
        return;
    }
    ui.set_clip_rect(ui.max_rect().intersect(ui.clip_rect()));
    ui.spacing_mut().item_spacing.y = 0.0;
    ui.add_space(4.0);
    everything(ui, cx, folder, state);
    ScrollArea::vertical()
        .id_salt(("git-files", folder))
        .auto_shrink([false, false])
        .show_rows(ui, ROW, state.files.len(), |ui, range| {
            ui.set_max_width(ui.available_width() - SIDE);
            for file in &state.files[range] {
                row(ui, cx, folder, file);
            }
        });
}

fn check(ui: &Ui, rect: Rect, id: Id, label: &str, on: bool, partly: bool) -> bool {
    let resp = ui.interact(rect, id, Sense::click());
    resp.widget_info(|| WidgetInfo::selected(Role::CheckBox, true, on, label));
    let square = Rect::from_center_size(rect.center(), Vec2::splat(BOX));
    let p = ui.painter();
    if on || partly {
        p.rect_filled(square, 5, color::accent());
        if on {
            icons::paint(p, square.shrink(3.0), Icon::Check, color::on_accent());
        } else {
            let line = Stroke::new(2.0, color::on_accent());
            p.hline(square.shrink(4.5).x_range(), square.center().y, line);
        }
    } else {
        let edge = if resp.hovered() {
            color::muted()
        } else {
            color::input_border()
        };
        p.rect_stroke(square, 5, Stroke::new(1.0, edge), StrokeKind::Inside);
    }
    resp.on_hover_cursor(CursorIcon::PointingHand).clicked()
}

fn box_of(row: Rect) -> Rect {
    Rect::from_min_size(row.min, vec2(8.0 + BOX + 8.0, row.height()))
}

fn everything(ui: &mut Ui, cx: &mut ViewContext<'_>, folder: &str, state: &GitState) {
    let desk = cx.state.git.entry(folder.to_owned()).or_default();
    let chosen = desk.chosen(state).len();
    let all = state.files.len();
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::click());
    let text = match state.more_files {
        0 => format!("{chosen} of {all} chosen"),
        more => format!("{chosen} of {all} chosen, {more} more not shown"),
    };
    let at = pos2(box_of(rect).right(), rect.center().y);
    let font = theme::sans(13.0);
    (ui.painter()).text(at, Align2::LEFT_CENTER, text, font, color::muted());
    let (on, partly) = (chosen == all, chosen > 0);
    let clicked = check(
        ui,
        box_of(rect),
        resp.id.with("all"),
        "Choose every file",
        on,
        partly,
    );
    if clicked || resp.clicked() {
        for file in &state.files {
            desk.choose(&file.path, !on);
        }
    }
}

fn row(ui: &mut Ui, cx: &mut ViewContext<'_>, folder: &str, file: &GitFile) {
    let resp = widgets::row(ui, ROW, &file.path, |p, rect, _| paint(p, rect, file));
    let desk = cx.state.git.entry(folder.to_owned()).or_default();
    let on = desk.is_chosen(&file.path);
    let label = format!("Commit {}", file.path);
    let id = Id::unique(("git-file", &file.path));
    let gone = file.change == GitChange::Deleted;
    let clicked = check(ui, box_of(resp.rect), id, &label, on, false);
    if clicked || (gone && resp.clicked()) {
        desk.choose(&file.path, !on);
    } else if resp.clicked() {
        cx.act(Action::ShowFile(file.path.clone()));
    }
}

fn paint(p: &Painter, rect: Rect, file: &GitFile) {
    let middle = rect.center().y;
    let mut right = rect.right() - 8.0;
    let mut write = |text: String, ink: Color32| {
        let at = pos2(right, middle);
        let written = p.text(at, Align2::RIGHT_CENTER, text, theme::mono(12.5), ink);
        right = written.left() - 6.0;
    };
    if file.removed > 0 {
        write(format!("-{}", file.removed), color::red());
    }
    if file.added > 0 {
        write(format!("+{}", file.added), color::green());
    }
    match file.change {
        GitChange::New => write("new".into(), color::muted()),
        GitChange::Deleted => write("deleted".into(), color::muted()),
        GitChange::Conflict => write("conflict".into(), color::red()),
        GitChange::Edited => {}
    }
    let left = box_of(rect).right();
    let font = theme::mono(12.5);
    let path = widgets::truncated(p, &file.path, font, color::text(), right - 4.0 - left);
    let at = pos2(left, middle - path.size().y / 2.0);
    p.galley(at, path, color::text());
}

fn work(ui: &mut Ui, cx: &mut ViewContext<'_>, folder: &str, state: &GitState) {
    let width = ui.available_width() - 2.0 * SIDE;
    let (rect, _) = ui.allocate_exact_size(
        vec2(ui.available_width(), FIELD + GAP + BUTTON),
        Sense::hover(),
    );
    let place = Rect::from_min_size(rect.min + vec2(SIDE, 0.0), vec2(width, rect.height()));
    let ui = &mut ui.new_child(UiBuilder::new().max_rect(place));
    ui.spacing_mut().item_spacing = Vec2::splat(GAP);
    let desk = cx.state.git.entry(folder.to_owned()).or_default();
    let field = TextField::new("What changed").hint("What changed");
    let field = field.id(Id::unique(("git-message", folder)));
    let field = field.show(ui, &mut desk.message);
    let entered = widgets::submitted(ui, &field);
    let (commit, free) = (desk.commit(state), desk.working.is_none());
    let push = match state.to_push {
        0 => "Push".to_owned(),
        count => format!("Push {count}"),
    };
    let size = vec2((width - 2.0 * GAP) / 3.0, BUTTON);
    let mut wanted = None;
    ui.horizontal(|ui| {
        let button = Button::accent("Commit")
            .enabled(commit.is_some())
            .size(size);
        if button.show(ui).clicked() || (entered && commit.is_some()) {
            wanted = commit;
        }
        let others = [
            (push.as_str(), &state.cant_push, GitWork::Push),
            (
                "Pull request",
                &state.cant_open_pull_request,
                GitWork::OpenPullRequest,
            ),
        ];
        for (text, problem, work) in others {
            let button = Button::quiet(text).enabled(free && problem.is_none());
            let mut button = button.size(size).show(ui);
            if let Some(problem) = problem {
                button = button.on_hover_text(problem);
            }
            if button.clicked() {
                wanted = Some(work);
            }
        }
    });
    if let Some(work) = wanted {
        cx.act(Action::WorkInGit(folder.to_owned(), work));
    }
}
