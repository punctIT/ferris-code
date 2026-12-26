use eframe::egui::{Id, RectAlign, Ui};

use crate::state::{Action, LookPart, Pick};
use crate::themes::MascotChoice;
use crate::ui::widgets::{self, MenuRow};
use crate::views::ViewContext;
use crate::views::settings::app::appearance::name_of;
use crate::views::settings::controls::{problem, select_button, setting};

const WIDTH: f32 = 220.0;
const EXPLAINED: &str =
    "Ferris, or your own: one GIF, or a folder with GIFs called idle, thinking, working, walking…";
const PICKS: [(&str, Pick); 2] = [
    ("A GIF…", Pick::Mascot),
    ("A folder of GIFs…", Pick::MascotFolder),
];

pub(super) fn show(ui: &mut Ui, cx: &mut ViewContext<'_>) {
    let choices = choices(cx);
    let chosen = cx.state.prefs.look.mascot;
    let chosen = choices.iter().position(|(choice, _)| *choice == chosen);
    let chosen = chosen.unwrap_or(0);
    setting(ui, "Mascot", EXPLAINED, WIDTH, |ui| {
        let button = select_button(ui, &choices[chosen].1, WIDTH);
        let id = Id::unique("mascot-menu");
        widgets::dropdown(&button, id, RectAlign::BOTTOM_END, WIDTH, |ui| {
            for (i, (choice, label)) in choices.iter().enumerate() {
                let row = MenuRow::new(label).selected(i == chosen);
                if row.show(ui).clicked() {
                    cx.state.prefs.look.mascot = *choice;
                    ui.close();
                }
            }
            for (label, pick) in PICKS {
                if MenuRow::new(label).show(ui).clicked() {
                    cx.act(Action::Browse(pick));
                    ui.close();
                }
            }
        });
    });
    problem(ui, cx.state.appearance.problem_with(LookPart::Mascot));
}

fn choices(cx: &ViewContext<'_>) -> Vec<(MascotChoice, String)> {
    let look = &cx.state.prefs.look;
    let appearance = &cx.state.appearance;
    let of_the_theme = match appearance.library.find(&look.theme) {
        Some(theme) => theme.mascot.clone(),
        None if look.mascot == MascotChoice::Theme => appearance.look.mascot.clone(),
        None => None,
    };
    let of_the_theme = of_the_theme.map(|mascot| {
        let label = format!("{} (from the theme)", mascot.name());
        (MascotChoice::Theme, label)
    });
    let ferris = (MascotChoice::Ferris, "Ferris".to_owned());
    let own = look.own_mascot.as_deref().map(name_of);
    let own = own.map(|name| (MascotChoice::Own, name));
    of_the_theme
        .into_iter()
        .chain([ferris])
        .chain(own)
        .collect()
}
