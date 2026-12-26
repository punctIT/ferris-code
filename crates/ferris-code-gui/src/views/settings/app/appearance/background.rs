use eframe::egui::{Id, RectAlign, Ui};

use crate::state::{Action, LookPart, Pick};
use crate::themes::BackgroundChoice;
use crate::ui::widgets::{self, MenuRow};
use crate::views::ViewContext;
use crate::views::settings::app::appearance::name_of;
use crate::views::settings::controls::{problem, select_button, setting};

const WIDTH: f32 = 220.0;
const CHOICES: [(BackgroundChoice, &str); 4] = [
    (BackgroundChoice::Theme, "From the theme"),
    (BackgroundChoice::Beach, "Beach"),
    (BackgroundChoice::Lights, "Lights"),
    (BackgroundChoice::Plain, "Plain"),
];
const EXPLAINED: &str = "Behind a new session: a GIF or picture of yours, or one of these.";

pub(super) fn show(ui: &mut Ui, cx: &mut ViewContext<'_>) {
    let look = &cx.state.prefs.look;
    let chosen = look.background;
    let own = look.picture.as_deref().map(name_of);
    let own = own.map(|name| (BackgroundChoice::Picture, name));
    let known = CHOICES.map(|(choice, label)| (choice, label.to_owned()));
    let choices: Vec<_> = known.into_iter().chain(own).collect();
    let shown = choices.iter().find(|(choice, _)| *choice == chosen);
    let shown = shown.unwrap_or(&choices[0]).1.clone();
    setting(ui, "Background", EXPLAINED, WIDTH, |ui| {
        let button = select_button(ui, &shown, WIDTH);
        let id = Id::unique("background-menu");
        widgets::dropdown(&button, id, RectAlign::BOTTOM_END, WIDTH, |ui| {
            for (choice, label) in &choices {
                let row = MenuRow::new(label).selected(*choice == chosen);
                if row.show(ui).clicked() {
                    cx.state.prefs.look.background = *choice;
                    ui.close();
                }
            }
            if MenuRow::new("A GIF or picture…").show(ui).clicked() {
                cx.act(Action::Browse(Pick::Background));
                ui.close();
            }
        });
    });
    problem(ui, cx.state.appearance.problem_with(LookPart::Background));
}
