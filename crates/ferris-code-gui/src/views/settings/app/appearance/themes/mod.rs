mod card;
mod gallery;

use eframe::egui::Ui;

use crate::state::{Action, Dialog, LookPart, Pick};
use crate::themes::library::Entry;
use crate::ui::widgets::Button;
use crate::views::ViewContext;
use crate::views::settings::app::appearance::themes::card::{Card, Wish};
use crate::views::settings::app::appearance::themes::gallery::Gallery;
use crate::views::settings::controls::problem;

pub(super) fn show(ui: &mut Ui, cx: &mut ViewContext<'_>) {
    let library = &cx.state.appearance.library;
    let entries: Vec<Entry<'_>> = library.entries().collect();
    let worn = &cx.state.prefs.look.theme;
    let gallery = Gallery {
        title: "theme",
        count: entries.len(),
        worn: entries.iter().position(|entry| entry.id() == worn),
        is_still: cx.state.reduce_motion,
    };
    let mut wish = None;
    gallery.show(ui, |ui, index, width| {
        let entry = &entries[index];
        let card = Card {
            entry,
            is_own: library.folder_of(entry.id()).is_some(),
            is_worn: entry.id() == worn,
            width,
            moves: !cx.state.reduce_motion,
        };
        if let Some(asked) = card.show(ui) {
            wish = Some((asked, entry.id().to_owned()));
        }
    });
    let broken = entries.iter().filter_map(|entry| match entry {
        Entry::Broken { id, problem } => Some(format!("{id}: {problem}")),
        Entry::Theme(_) => None,
    });
    for told in broken {
        problem(ui, Some(&told));
    }
    drop(entries);
    problem(ui, cx.state.appearance.problem_with(LookPart::Theme));
    ui.add_space(10.0);
    buttons(ui, cx);
    ui.add_space(4.0);
    if let Some((wish, id)) = wish {
        grant(cx, wish, id);
    }
}

fn buttons(ui: &mut Ui, cx: &mut ViewContext<'_>) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 10.0;
        let is_free = !cx.state.appearance.making;
        let label = if is_free {
            "Add a theme…"
        } else {
            "One moment…"
        };
        if Button::strong(label).enabled(is_free).show(ui).clicked() && is_free {
            cx.act(Action::Browse(Pick::Theme));
        }
        if Button::quiet("Make my own").show(ui).clicked() && is_free {
            cx.act(Action::MakeTheme);
        }
        if Button::quiet("Open folder").show(ui).clicked() {
            cx.act(Action::ShowThemes);
        }
    });
}

fn grant(cx: &mut ViewContext<'_>, wish: Wish, id: String) {
    let library = &cx.state.appearance.library;
    match wish {
        Wish::Wear => {
            if cx.state.prefs.look.theme != id {
                cx.state.prefs.look.wear(id);
            }
        }
        Wish::Open => {
            let folder = library.folder_of(&id);
            if let Some(folder) = folder.map(|folder| folder.display().to_string()) {
                cx.act(Action::ShowFolder(folder));
            }
        }
        Wish::Remove => {
            let name = library.find(&id).map(|theme| theme.name.clone());
            let name = name.unwrap_or_else(|| id.clone());
            cx.act(Action::Ask(Dialog::RemoveTheme { id, name }));
        }
    }
}
