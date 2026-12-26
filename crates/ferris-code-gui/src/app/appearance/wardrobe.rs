use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::Duration;

use eframe::egui::{Context, Theme, ViewportId};

use crate::mascot;
use crate::state::{LookPart, SettingsPage, ThemeChoice, UiState};
use crate::themes::library::built_in;
use crate::themes::{Look, LookChoice, Theme as Dress};
use crate::ui::images::film;
use crate::ui::theme::fonts::Fonts;
use crate::ui::theme::{self, Fade};

const LOOKS_AGAIN: Duration = Duration::from_secs(1);

type Made = Result<String, String>;

struct Making {
    made: Receiver<Made>,
    opens: bool,
}

#[derive(Default)]
pub(in crate::app) struct Wardrobe {
    worn: Option<(Arc<Dress>, LookChoice)>,
    fonts: Option<Fonts>,
    fade: Fade,
    making: Option<Making>,
    changed: bool,
    was_away: bool,
}

impl Wardrobe {
    pub(in crate::app) fn follow(&mut self, ctx: &Context, state: &mut UiState) -> Option<PathBuf> {
        let opens = self.collect_made(state);
        let (now, is_here) = ctx.input(|i| (i.time, i.focused));
        let is_back = std::mem::replace(&mut self.was_away, !is_here) && is_here;
        let settings = &state.settings;
        let is_shown = settings.open && settings.page == SettingsPage::Appearance;
        if is_shown || is_back {
            state.appearance.library.keep_fresh(now);
        }
        if is_shown {
            state.appearance.fonts.look(ctx);
            ctx.request_repaint_after(LOOKS_AGAIN);
        }
        self.wear(ctx, state);
        let look = &state.appearance.look;
        let light = look.is_light(match state.prefs.theme {
            ThemeChoice::Dark => false,
            ThemeChoice::Light => true,
            ThemeChoice::System => ctx.system_theme() == Some(Theme::Light),
        });
        let palette = look.palette(light);
        self.fade.follow(ctx, palette, light, state.reduce_motion);
        opens
    }

    pub(super) fn look_again(&mut self) {
        self.changed = true;
    }

    fn wear(&mut self, ctx: &Context, state: &mut UiState) {
        let choice = &state.prefs.look;
        let worn = self.worn.as_ref();
        let last = || worn.filter(|(theme, _)| theme.id == choice.theme);
        let theme = state.appearance.library.find(&choice.theme);
        let theme = theme
            .or_else(|| last().map(|(theme, _)| theme.clone()))
            .unwrap_or_else(built_in::usual_theme);
        let is_same = worn.is_some_and(|(known, _)| Arc::ptr_eq(known, &theme));
        let is_chosen = worn.is_some_and(|(_, chosen)| chosen == choice);
        let changed = std::mem::take(&mut self.changed);
        if is_same && is_chosen && !changed {
            return;
        }
        let look = Look::of(&theme, choice);
        let before = &state.appearance.look;
        if self.fonts.as_ref() != Some(&look.text.fonts) {
            theme::write_with(ctx, &look.text.fonts);
            self.fonts = Some(look.text.fonts.clone());
        }
        theme::write_as_large_as(ctx, look.text.size, look.text.code_size);
        if worn.is_some() && !is_same || changed || before.background != look.background {
            film::forget_all(ctx);
        }
        mascot::wear(ctx, look.mascot.clone());
        self.worn = Some((theme, choice.clone()));
        state.appearance.look = Arc::new(look);
    }

    fn collect_made(&mut self, state: &mut UiState) -> Option<PathBuf> {
        let made = match self.making.as_ref()?.made.try_recv() {
            Ok(made) => made,
            Err(TryRecvError::Empty) => return None,
            Err(TryRecvError::Disconnected) => Err("The theme can't be made.".into()),
        };
        let opens = self.making.take().is_some_and(|making| making.opens);
        let appearance = &mut state.appearance;
        appearance.making = false;
        appearance.library.look_again();
        match made {
            Ok(id) => {
                appearance.tell(LookPart::Theme, None);
                let folder = appearance.library.folder_of(&id).filter(|_| opens);
                let folder = folder.map(ToOwned::to_owned);
                state.prefs.look.wear(id);
                folder
            }
            Err(problem) => {
                appearance.tell(LookPart::Theme, Some(problem));
                None
            }
        }
    }

    pub(super) fn make(
        &mut self,
        ctx: &Context,
        state: &mut UiState,
        opens: bool,
        make: impl FnOnce(PathBuf) -> Made + Send + 'static,
    ) {
        if self.making.is_some() {
            return;
        }
        let appearance = &mut state.appearance;
        appearance.tell(LookPart::Theme, None);
        let Ok(shelves) = appearance.library.prepared_folder().map(ToOwned::to_owned) else {
            let problem = "The themes folder can't be made.".to_owned();
            appearance.tell(LookPart::Theme, Some(problem));
            return;
        };
        let (done, made) = channel();
        self.making = Some(Making { made, opens });
        appearance.making = true;
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = done.send(make(shelves));
            ctx.request_repaint_of(ViewportId::ROOT);
        });
    }
}
