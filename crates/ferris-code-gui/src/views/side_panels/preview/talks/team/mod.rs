mod tasks;

use eframe::egui::{CentralPanel, Frame, Id, Margin, Panel, Popup, RectAlign, ScrollArea, Ui};

use common::Correspondent;

use crate::state::store::{OpenSession, Reader};
use crate::state::{Action, TeamLook};
use crate::ui::icons::Icon;
use crate::ui::text::selection;
use crate::ui::theme::color;
use crate::ui::widgets::{self, MenuRow};
use crate::views::ViewContext;
use crate::views::session::conversation::Offscreen;
use crate::views::shared::agents::letters::{letter, shown};
use crate::views::shared::agents::words;
use crate::views::side_panels::preview::note;
use crate::views::side_panels::preview::talks::input::Input;
use crate::views::side_panels::preview::talks::team::tasks::tasks;

const MENU: f32 = 300.0;
const TASKS: f32 = 0.45;

pub(in crate::views::side_panels::preview) fn team(
    ui: &mut Ui,
    cx: &mut ViewContext<'_>,
    open: &OpenSession,
) {
    let session = open.summary.id;
    Panel::bottom(Id::unique(("team-words", session.0)))
        .show_separator_line(false)
        .frame(Frame::new().inner_margin(Margin::same(12)))
        .show(ui, |ui| {
            readers(ui, cx, open);
            ui.add_space(4.0);
            let input = Input {
                to: session,
                label: "Message to the team",
                hint: "Write to the team…",
                sends: Action::SendToTeam(session),
                can_stop: false,
                is_shown: true,
                takes_focus: true,
            };
            input.show(ui, cx);
        });
    if !open.team.tasks.is_empty() {
        let most = ui.available_height() * TASKS;
        Panel::top(Id::unique(("team-tasks", session.0)))
            .frame(Frame::new().inner_margin(Margin::symmetric(8, 6)))
            .show(ui, |ui| tasks(ui, cx, session, &open.team.tasks, most));
    }
    if !open.agents().is_empty() || !open.team.letters.is_empty() {
        Panel::top(Id::unique(("team-shown", session.0)))
            .show_separator_line(false)
            .frame(Frame::new().inner_margin(Margin::symmetric(12, 8)))
            .show(ui, |ui| whose(ui, cx, open));
    }
    CentralPanel::no_frame().show(ui, |ui| letters(ui, cx, open));
}

fn whose(ui: &mut Ui, cx: &mut ViewContext<'_>, open: &OpenSession) {
    let session = open.summary.id;
    let view = cx.state.preview.drafts.get(&session).map(|d| &d.team);
    let now = view.and_then(|view| view.letters_of.clone());
    let name = |who: &Option<Correspondent>| who.as_ref().map_or_else(|| "All".into(), shown);
    let id = Id::unique(("whose messages of the team", session.0));
    let is_open = Popup::is_id_open(ui.ctx(), id);
    let label = format!("Messages shown: {}", name(&now));
    let icon = Some((Icon::List, color::secondary()));
    let most = ui.available_width();
    let button = widgets::picker(ui, icon, &name(&now), &label, is_open, most);
    let width = MENU.min(most);
    widgets::dropdown(&button, id, RectAlign::BOTTOM_START, width, |ui| {
        widgets::menu_list(ui, |ui| {
            let always = [None, Some(Correspondent::User), Some(Correspondent::Main)];
            let agents = open.agents().into_iter();
            let agents = agents.map(|a| Some(Correspondent::Agent(a.title.clone())));
            for who in always.into_iter().chain(agents) {
                let row = MenuRow::new(&name(&who)).selected(who == now).show(ui);
                if row.clicked() {
                    let look = TeamLook::LettersOf(who);
                    cx.act(Action::LookAtTeam { session, look });
                    ui.close();
                }
            }
        });
    });
}

fn readers(ui: &mut Ui, cx: &mut ViewContext<'_>, open: &OpenSession) {
    let session = open.summary.id;
    let drafts = &cx.state.preview.drafts;
    let chosen = drafts.get(&session).and_then(|draft| draft.reader);
    let now = open.reader(chosen);
    let id = Id::unique(("readers of the team", session.0));
    let is_open = Popup::is_id_open(ui.ctx(), id);
    let label = format!("Who reads this: {}", now.name());
    let icon = Some((Icon::Chat, color::secondary()));
    let most = ui.available_width();
    let button = widgets::picker(ui, icon, now.name(), &label, is_open, most);
    widgets::dropdown(&button, id, RectAlign::TOP_START, MENU.min(most), |ui| {
        widgets::menu_list(ui, |ui| {
            let everyone = open.anyone_at_work().then_some(Reader::Everyone);
            let agents = open.agents().into_iter().map(Reader::Agent);
            for reader in everyone.into_iter().chain([Reader::Main]).chain(agents) {
                let row = MenuRow::new(reader.name()).selected(reader == now);
                let row = match reader {
                    Reader::Agent(agent) => row.note(words(agent.state).short),
                    _ => row,
                };
                if row.show(ui).clicked() {
                    cx.act(Action::ChooseReader {
                        session,
                        reader: reader.session(session),
                    });
                    ui.close();
                }
            }
        });
    });
}

fn letters(ui: &mut Ui, cx: &mut ViewContext<'_>, open: &OpenSession) {
    let view = cx.state.preview.drafts.get(&open.summary.id);
    let all = open.team.letters.iter().enumerate();
    let is_shown = |written: &_| view.is_none_or(|draft| draft.team.shows(written));
    let letters: Vec<_> = all.filter(|(_, written)| is_shown(written)).collect();
    if letters.is_empty() {
        note(ui, "None");
        return;
    }
    let place = Id::unique(("letters of the team", open.summary.id.0));
    ScrollArea::vertical()
        .id_salt(place)
        .auto_shrink(false)
        .stick_to_bottom(true)
        .show(ui, |ui| {
            selection::zone(ui, place, |ui| {
                Frame::new()
                    .inner_margin(Margin::symmetric(14, 16))
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 18.0;
                        let offscreen = Offscreen::new(ui);
                        for (i, written) in letters {
                            let mark = Some(written.text.len());
                            let own = Id::unique(("letter", open.summary.id.0, i));
                            offscreen.show(ui, own, mark, |ui| letter(ui, cx, written));
                        }
                    });
            });
        });
}
