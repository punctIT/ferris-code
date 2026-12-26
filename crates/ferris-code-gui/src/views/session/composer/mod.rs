mod footer;
mod lists;

use std::sync::Arc;

use eframe::egui::{
    Align2, ColorImage, Event, EventFilter, Frame, Id, Margin, Rect, RichText, Role, Shadow,
    Stroke, TextBuffer, TextEdit, Ui, WidgetInfo,
    text::{CCursor, CCursorRange, LayoutJob, TextFormat},
};

use common::{Prompts, SessionKind, Workspace, mentions};

use crate::state::Action;
use crate::state::composer::suggestions::missing_words;
use crate::ui::theme::{self, color};
use crate::ui::widgets::{self, keys::wants_to_send};
use crate::views::ViewContext;
use crate::views::session::composer::footer::footer;
pub use crate::views::session::composer::footer::send_mark;
pub use crate::views::session::composer::lists::waiting::waiting;

const TEXT: f32 = 15.0;
const MOST_OF_THE_WINDOW: f32 = 0.3;
const LEAST_ROOM: f32 = 90.0;
const MOST_ROOM: f32 = 240.0;

pub struct Options<'a> {
    pub kind: SessionKind,
    pub rows: usize,
    pub menu_down: bool,
    pub busy: bool,
    pub workspace: Option<&'a Workspace>,
    pub fixed_workspace: bool,
}

pub fn show(ui: &mut Ui, cx: &mut ViewContext<'_>, opts: Options<'_>) -> Rect {
    let id = ui.make_persistent_id(("composer-input", cx.state.view));
    let focused = ui.memory(|m| m.has_focus(id));
    let state = TextEdit::load_state(ui.ctx(), id).filter(|_| focused);
    let cursor = state.and_then(|state| state.cursor.char_range());
    let cursor = cursor.map(|range| range.primary.index.0);
    let entries = lists::suggestions::entries(cx, focused, cursor);
    lists::suggestions::keys(ui, cx, &entries);
    let placeholder = match opts.kind {
        _ if opts.busy => "Tell the agent something while it works…",
        SessionKind::Code => "Describe what to build, fix or explain…",
        SessionKind::Chat => "Write a message…",
    };
    let rect = Frame::new()
        .fill(color::surface())
        .stroke(Stroke::new(1.0, color::input_border()))
        .corner_radius(14)
        .inner_margin(Margin {
            left: 14,
            right: 10,
            top: 14,
            bottom: 10,
        })
        .shadow(Shadow {
            offset: [0, 8],
            blur: 24,
            spread: 0,
            color: theme::shadow(90),
        })
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 8.0;
            lists::attachments::list(ui, cx);
            lists::attachments::warning(ui, cx);
            let room = room(ui.ctx().content_rect().height());
            widgets::scrolled_text(ui, id, room, |ui| input(ui, cx, id, placeholder, &opts));
            footer(ui, cx, &opts);
        })
        .response
        .rect;
    lists::suggestions::list(ui, cx, &entries, rect, opts.menu_down);
    rect
}

fn room(window: f32) -> f32 {
    (window * MOST_OF_THE_WINDOW).clamp(LEAST_ROOM, MOST_ROOM)
}

fn input(ui: &mut Ui, cx: &mut ViewContext<'_>, id: Id, placeholder: &str, opts: &Options<'_>) {
    let focused = ui.memory(|m| m.has_focus(id));
    for image in ui.input(|input| pasted(&input.events)) {
        cx.act(Action::PastePicture(image));
    }
    if focused && wants_to_send(ui, cx.state.prefs.send_with_enter) {
        cx.act(Action::Send);
    }
    let prompts = cx.store.prompts(cx.state.folder(cx.store));
    let scope = cx.state.scope(cx.store);
    let known = scope.in_folder.then_some(prompts);
    let mut layouter = |ui: &Ui, text: &dyn TextBuffer, width: f32| {
        let job = colored(text.as_str(), known, width);
        ui.fonts_mut(|fonts| fonts.layout_job(job))
    };
    let mut output = TextEdit::multiline(&mut cx.state.composer.text)
        .id(id)
        .frame(Frame::NONE)
        .margin(Margin::symmetric(4, 2))
        .hint_text(RichText::new(placeholder).color(color::muted()))
        .font(theme::sans(TEXT))
        .text_color(color::text())
        .layouter(&mut layouter)
        .desired_rows(opts.rows)
        .desired_width(f32::INFINITY)
        .event_filter(EventFilter {
            tab: true,
            horizontal_arrows: true,
            vertical_arrows: true,
            escape: true,
        })
        .show(ui);
    let end = CCursor::new(cx.state.composer.text.chars().count());
    if let Some(cursor) = cx.state.composer.suggestions.cursor.take() {
        let range = Some(CCursorRange::one(CCursor::new(cursor)));
        output.state.cursor.set_char_range(range);
        output.state.clone().store(ui.ctx(), id);
    }
    if let Some(hint) = missing_words(&cx.state.composer.text, prompts, scope) {
        let place = output.galley.pos_from_cursor(end);
        let at = output.galley_pos + place.left_top().to_vec2();
        let font = theme::sans(TEXT);
        ui.painter()
            .text(at, Align2::LEFT_TOP, hint, font, color::muted());
    }
    let resp = output.response.response;
    resp.widget_info(|| WidgetInfo::labeled(Role::TextInput, true, "Message"));
    if !ui.memory(|m| m.focused().is_some()) && !resp.lost_focus() {
        resp.request_focus();
    }
}

fn pasted(events: &[Event]) -> Vec<Arc<ColorImage>> {
    let images = events.iter().filter_map(|event| match event {
        Event::PasteImage(image) => Some(image.clone()),
        _ => None,
    });
    images.collect()
}

fn colored(text: &str, known: Option<&Prompts>, width: f32) -> LayoutJob {
    let plain = TextFormat::simple(theme::sans(TEXT), color::text());
    let agent = TextFormat::simple(theme::sans(TEXT), color::accent_text());
    let agents = known.map_or(&[][..], |prompts| &prompts.agents);
    let mut job = LayoutJob::default();
    job.wrap.max_width = width;
    let mut from = 0;
    for mention in mentions(text) {
        if agents.iter().any(|agent| agent.is_called(mention.name)) {
            job.append(&text[from..mention.at], 0.0, plain.clone());
            job.append(&text[mention.at..mention.end()], 0.0, agent.clone());
            from = mention.end();
        }
    }
    job.append(&text[from..], 0.0, plain);
    job
}

#[cfg(test)]
mod tests {
    use common::{Abilities, AgentInfo, Origin, SubagentKind};

    use super::*;

    #[test]
    fn known_agents_stand_out_in_the_text() {
        let prompts = Prompts {
            skills: Vec::new(),
            agents: vec![AgentInfo {
                kind: SubagentKind::Explore,
                description: String::new(),
                can: Abilities::default(),
                model: None,
                origin: Origin::BuiltIn,
                file: None,
            }],
        };
        let parts = |known| {
            let job = colored("ask @explore, not @nobody", known, 200.0);
            let texts = job.sections.iter();
            let texts = texts.map(|section| {
                job.text[section.byte_range.start.0..section.byte_range.end.0].to_owned()
            });
            texts.collect::<Vec<_>>()
        };
        assert_eq!(parts(Some(&prompts)), ["ask ", "@explore", ", not @nobody"]);
        assert_eq!(parts(None), ["ask @explore, not @nobody"]);
    }

    #[test]
    fn a_message_gets_more_room_in_a_larger_window() {
        assert!(room(200.0) < room(600.0) && room(600.0) < room(4000.0));
    }
}
