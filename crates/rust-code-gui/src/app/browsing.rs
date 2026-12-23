use std::time::{Duration, Instant};

use eframe::EmbeddedViews;
use eframe::egui::{self, EmbeddedViewOutput, OpenUrl, Rect, ViewportId};

use common::{SessionId, data};

use crate::app::RustCodeApp;
use crate::platform::web::{Area, Browser, Move, News, Place, Start, Trouble};
use crate::state::site::is_web;
use crate::state::{PreviewKind, PreviewTab};
use crate::ui::theme;
use crate::views::preview::{SITE_ROUNDING, site_view};

const FOLDER: &str = "browser";
const STAGES: [(Duration, Rest); 3] = [
    (Duration::from_secs(5), Rest::Light),
    (Duration::from_secs(30), Rest::Deep),
    (Duration::from_mins(10), Rest::Over),
];
const LISTEN_AGAIN: Duration = Duration::from_secs(10);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Rest {
    None,
    Light,
    Deep,
    Over,
}

pub(super) struct Browsing {
    window: EmbeddedViews,
    page: Option<Page>,
}

struct Page {
    session: SessionId,
    browser: Browser,
    out_of_sight: Option<Instant>,
    rest: Rest,
    window_at: Option<Rect>,
}

impl Browsing {
    pub(super) fn new(window: EmbeddedViews) -> Self {
        Self { window, page: None }
    }

    pub(super) fn has_focus(&self) -> bool {
        let page = self.page.as_ref();
        page.is_some_and(|page| page.browser.has_focus())
    }

    pub(super) fn close(&mut self) {
        self.page = None;
    }
}

impl Page {
    fn show(&mut self, place: Place) {
        self.browser.show(place);
        self.out_of_sight = None;
        self.rest = Rest::None;
    }

    fn hide(&mut self) {
        self.browser.hide();
        self.out_of_sight.get_or_insert_with(Instant::now);
    }

    fn rest(&mut self, now: Instant) -> Option<Duration> {
        let unseen = now.saturating_duration_since(self.out_of_sight?);
        let (due, next) = due(unseen);
        if due > Rest::Light && self.browser.is_heard() {
            return Some(LISTEN_AGAIN);
        }
        if due > self.rest {
            self.rest = due;
            match due {
                Rest::Light => self.browser.save_memory(),
                Rest::Deep => self.browser.stand_still(),
                Rest::None | Rest::Over => {}
            }
        }
        next
    }
}

fn due(unseen: Duration) -> (Rest, Option<Duration>) {
    let mut now = Rest::None;
    for (after, rest) in STAGES {
        if unseen < after {
            return (now, Some(after - unseen));
        }
        now = rest;
    }
    (now, None)
}

impl RustCodeApp {
    pub(super) fn open_link(&mut self, ctx: &egui::Context, address: String) {
        match self.code_session().filter(|_| is_web(&address)) {
            Some(session) => self.open_site(session, address),
            None => ctx.open_url(OpenUrl::new_tab(address)),
        }
    }

    pub(super) fn open_site(&mut self, session: SessionId, address: String) {
        let kind = PreviewKind::Site;
        self.state.preview.show(PreviewTab { session, kind });
        let running = self.browsing.page.as_ref();
        if let Some(page) = running.filter(|page| page.session == session) {
            page.browser.open(&address);
        }
        if let Some(site) = self.state.preview.sites.get_mut(&session) {
            site.go_to(address);
        }
    }

    pub(super) fn step_in_site(&mut self, step: Move) {
        let Some(session) = self.code_session() else {
            return;
        };
        let running = self.browsing.page.as_ref();
        if let Some(page) = running.filter(|page| page.session == session) {
            page.browser.make(step);
        } else if let Some(site) = self.state.preview.sites.get_mut(&session) {
            site.go_to(site.address.clone());
        }
    }

    pub(super) fn keep_browsing(&mut self, ctx: &egui::Context) {
        let Some(page) = &mut self.browsing.page else {
            return;
        };
        let Some(site) = self.state.preview.sites.get_mut(&page.session) else {
            self.browsing.page = None;
            return;
        };
        let mut is_broken = false;
        for news in page.browser.news() {
            is_broken |= matches!(news, News::Broken(_));
            site.hear(news);
        }
        if self.hidden || ctx.input(|i| i.viewport().minimized == Some(true)) {
            page.hide();
        }
        let next = page.rest(Instant::now());
        if is_broken || page.rest == Rest::Over {
            site.rests();
            self.browsing.page = None;
            return;
        }
        if let Some(next) = next {
            ctx.request_repaint_after_for(next, ViewportId::ROOT);
        }
        page.browser.follow_theme(theme::is_light());
        let pressed = ctx.input(|i| i.pointer.any_pressed());
        if pressed && page.browser.has_focus() {
            page.browser.give_focus_back();
        }
    }

    pub(super) fn place_page(&mut self, ctx: &egui::Context, views: &[EmbeddedViewOutput]) {
        let view = views.iter().find(|view| view.id == site_view());
        let place = view.and_then(|view| self.place_of(ctx, view));
        let (Some(place), Some(session)) = (place, self.code_session()) else {
            if let Some(page) = &mut self.browsing.page {
                page.hide();
                let next = page.rest(Instant::now()).unwrap_or(LISTEN_AGAIN);
                ctx.request_repaint_after(next);
            }
            return;
        };
        if !place.covered.is_empty() {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
        let running = self.browsing.page.as_ref();
        if running.is_none_or(|page| page.session != session) {
            self.browsing.page = None;
            self.start_page(ctx, session, place.clone());
        }
        let Some(page) = &mut self.browsing.page else {
            return;
        };
        page.show(place);
        let window_at = ctx.input(|i| i.viewport().outer_rect);
        if page.window_at != window_at {
            page.window_at = window_at;
            page.browser.window_moved();
        }
    }

    fn start_page(&mut self, ctx: &egui::Context, session: SessionId, place: Place) {
        let Some(site) = self.state.preview.sites.get_mut(&session) else {
            return;
        };
        let ctx = ctx.clone();
        let wake = ctx.clone();
        let browser = data::local_folder().and_then(|folder| {
            let start = Start {
                address: &site.address,
                folder: &folder.join(FOLDER),
                place,
                light: theme::is_light(),
                wake: Box::new(move || wake.request_repaint_of(ViewportId::ROOT)),
            };
            Browser::start(&self.browsing.window, start)
        });
        match browser {
            Some(browser) => {
                site.busy = true;
                self.browsing.page = Some(Page {
                    session,
                    browser,
                    out_of_sight: None,
                    rest: Rest::None,
                    window_at: None,
                });
            }
            None => {
                site.hear(News::Broken(Trouble::NoEngine));
                ctx.request_repaint();
            }
        }
    }

    fn place_of(&self, ctx: &egui::Context, view: &EmbeddedViewOutput) -> Option<Place> {
        let session = self.code_session()?;
        let site = self.state.preview.sites.get(&session)?;
        let scale = ctx.pixels_per_point();
        let over = [&view.egui_paint_areas[..], &view.egui_input_areas[..]].concat();
        let is_covered = over.iter().any(|over| over.contains_rect(view.visible));
        let rounding = if site.whole_window { 0 } else { SITE_ROUNDING };
        (!is_covered).then(|| Place {
            area: pixels(view.rect, scale),
            covered: over.iter().map(|over| pixels(*over, scale)).collect(),
            rounding: (f32::from(rounding) * scale).round() as i32,
        })
    }
}

fn pixels(rect: Rect, scale: f32) -> Area {
    let at = |points: f32| (points * scale).round() as i32;
    Area {
        left: at(rect.left()),
        top: at(rect.top()),
        right: at(rect.right()),
        bottom: at(rect.bottom()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_out_of_sight_rests_more_and_more() {
        let after = |seconds| due(Duration::from_secs(seconds));
        let wait = |seconds| Some(Duration::from_secs(seconds));
        assert_eq!(after(0), (Rest::None, wait(5)));
        assert_eq!(after(5), (Rest::Light, wait(25)));
        assert_eq!(after(29), (Rest::Light, wait(1)));
        assert_eq!(after(30), (Rest::Deep, wait(570)));
        assert_eq!(after(600), (Rest::Over, None));
        assert_eq!(after(9_000), (Rest::Over, None));
    }

    #[test]
    fn places_are_in_whole_pixels() {
        let rect = Rect::from_min_max(egui::pos2(10.2, 0.0), egui::pos2(100.5, 50.0));
        let area = pixels(rect, 1.5);
        assert_eq!((area.left, area.top), (15, 0));
        assert_eq!((area.right, area.bottom), (151, 75));
    }
}
