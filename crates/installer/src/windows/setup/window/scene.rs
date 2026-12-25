use windows::core::Result;

use crate::windows::setup::steps::pages::{Page, Press};
use crate::windows::setup::window::canvas::{Canvas, Font, Fonts, Words};
use crate::windows::setup::window::ferris::Ferris;
use crate::windows::setup::window::shapes::{Color, HEIGHT, Rect, WIDTH};

const NIGHT: Color = Color::new(0x141312);
const TITLE: Color = Color::new(0xFFFFFF);
const TEXT: Color = Color::new(0xCFC9C2);
const ACCENT: Color = Color::new(0xE8642C);
const ACCENT_HOVER: Color = Color::new(0xF27A45);
const ON_ACCENT: Color = Color::new(0x140E0B);
const QUIET: Color = Color::new(0x1C1A19);
const QUIET_HOVER: Color = Color::new(0x2A2624);
const LIGHT: Color = Color::new(0xEDE9E4);
const GLOW: Color = Color::new(0xF76B24);

const TITLE_FONT: Font = Font {
    size: 28.0,
    weight: 600,
};
const TEXT_FONT: Font = Font {
    size: 14.5,
    weight: 400,
};
const BUTTON_FONT: Font = Font {
    size: 14.0,
    weight: 600,
};

const MARGIN: f32 = 36.0;
const TOP: f32 = 48.0;
const WIDEST: f32 = 440.0;
const TALLEST: f32 = 120.0;
const BUTTON: f32 = 36.0;
const ROUND: f32 = 9.0;
const SUN: [f32; 2] = [0.9 * WIDTH, 0.45 * HEIGHT];
const TRACK: f32 = 260.0;
const APPEAR: f32 = 0.22;
const RISE: f32 = 7.0;

pub const CLOSE: Rect = Rect::new(WIDTH - 46.0, 0.0, 46.0, 34.0);
pub const HIDE: Rect = Rect::new(WIDTH - 92.0, 0.0, 46.0, 34.0);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spot {
    Offer(usize),
    Hide,
    Close,
}

struct Button {
    press: Press,
    is_main: bool,
    words: Words,
    at: Rect,
}

pub struct Scene {
    page: Page,
    title: Words,
    text: Words,
    buttons: Vec<Button>,
    ferris: Ferris,
    since: f32,
    pub hovered: Option<Spot>,
    pub held: Option<Spot>,
    pub focused: Option<usize>,
}

impl Scene {
    pub fn new(fonts: &Fonts, page: Page) -> Result<Self> {
        let ferris = Ferris::new(page.mood);
        let (title, text, buttons) = arrange(fonts, &page)?;
        Ok(Self {
            page,
            title,
            text,
            buttons,
            ferris,
            since: 0.0,
            hovered: None,
            held: None,
            focused: None,
        })
    }

    pub fn change(&mut self, fonts: &Fonts, page: Page, now: f32) -> Result<()> {
        (self.title, self.text, self.buttons) = arrange(fonts, &page)?;
        self.ferris.change(page.mood, now);
        self.page = page;
        self.since = now;
        (self.hovered, self.held) = (None, None);
        self.focused = self.focused.filter(|_| !self.buttons.is_empty()).map(|_| 0);
        Ok(())
    }

    pub fn page(&self) -> &Page {
        &self.page
    }

    pub fn spot(&self, at: [f32; 2]) -> Option<Spot> {
        if CLOSE.contains(at) {
            return (!self.page.is_busy()).then_some(Spot::Close);
        }
        if HIDE.contains(at) {
            return Some(Spot::Hide);
        }
        let found = self
            .buttons
            .iter()
            .position(|button| button.at.contains(at));
        found.map(Spot::Offer)
    }

    pub fn press(&self, offer: usize) -> Option<Press> {
        self.buttons.get(offer).map(|button| button.press)
    }

    pub fn chosen(&self) -> Option<usize> {
        let first = self.buttons.first().filter(|button| button.is_main);
        self.focused.or(first.map(|_| 0))
    }

    pub fn focus_next(&mut self, back: bool) {
        let count = self.buttons.len();
        if count == 0 {
            return;
        }
        let step = if back { count - 1 } else { 1 };
        self.focused = Some(match self.focused {
            Some(at) => (at + step) % count,
            None => 0,
        });
    }

    pub fn draw(&self, canvas: &Canvas, now: f32, is_still: bool) -> Result<()> {
        let whole = Rect::new(0.0, 0.0, WIDTH, HEIGHT);
        canvas.beach(whole);
        let breath = if is_still { 0.0 } else { (0.9 * now).sin() };
        canvas.glow(SUN, 150.0, GLOW.faded(0.13 + 0.06 * breath))?;
        let down = [0.0, 0.62 * HEIGHT];
        canvas.shade(whole, [0.0, 0.0], down, NIGHT.faded(0.62))?;

        if is_still {
            canvas.ferris(&self.ferris.still());
        } else {
            self.ferris
                .sprites(now)
                .for_each(|sprite| canvas.ferris(&sprite));
        }

        let shown = if is_still {
            1.0
        } else {
            ((now - self.since) / APPEAR).clamp(0.0, 1.0)
        };
        let shown = if self.since == 0.0 { 1.0 } else { shown };
        let rise = RISE * (1.0 - shown) * (1.0 - shown);
        canvas.words(&self.title, [MARGIN, TOP + rise], TITLE.faded(shown));
        let under = TOP + self.title.size[1] + 6.0 + rise;
        if self.page.is_busy() {
            self.draw_track(canvas, under + 14.0, now, is_still);
        } else {
            canvas.words(&self.text, [MARGIN, under], TEXT.faded(shown));
        }
        for (place, button) in self.buttons.iter().enumerate() {
            self.draw_button(canvas, place, button, shown, rise);
        }
        self.draw_corner(canvas);
        Ok(())
    }

    fn draw_button(&self, canvas: &Canvas, place: usize, button: &Button, shown: f32, rise: f32) {
        let spot = Some(Spot::Offer(place));
        let is_hovered = self.hovered == spot;
        let is_held = is_hovered && self.held == spot;
        let at = button.at.moved(rise);
        let fill = match (button.is_main, is_hovered) {
            (true, false) => ACCENT,
            (true, true) => ACCENT_HOVER,
            (false, false) => QUIET.faded(0.78),
            (false, true) => QUIET_HOVER.faded(0.92),
        };
        canvas.fill(at, ROUND, fill.faded(shown));
        if !button.is_main {
            canvas.outline(at.grown(-0.5), ROUND, 1.0, LIGHT.faded(0.14 * shown));
        }
        if is_held {
            canvas.fill(at, ROUND, NIGHT.faded(0.18));
        }
        if self.focused == Some(place) {
            canvas.outline(at.grown(3.0), ROUND + 3.0, 1.5, LIGHT.faded(0.75 * shown));
        }
        let ink = if button.is_main { ON_ACCENT } else { LIGHT };
        let [x, y] = at.center();
        let [width, height] = button.words.size;
        let corner = [x - 0.5 * width, y - 0.5 * height - 0.5];
        canvas.words(&button.words, corner, ink.faded(shown));
    }

    fn draw_track(&self, canvas: &Canvas, top: f32, now: f32, is_still: bool) {
        let whole = Rect::new(MARGIN, top, TRACK, 4.0);
        canvas.fill(whole, 2.0, LIGHT.faded(0.16));
        let wide = 0.36 * TRACK;
        let along = if is_still {
            0.5
        } else {
            0.5 - 0.5 * (2.4 * (now - self.since)).cos()
        };
        let part = Rect::new(MARGIN + along * (TRACK - wide), top, wide, 4.0);
        canvas.fill(part, 2.0, ACCENT);
    }

    fn draw_corner(&self, canvas: &Canvas) {
        let back = |spot, at: Rect| {
            if self.hovered == Some(spot) {
                canvas.fill(at, 0.0, LIGHT.faded(0.12));
            }
        };
        back(Spot::Hide, HIDE);
        back(Spot::Close, CLOSE);
        let ink = |is_off| TEXT.faded(if is_off { 0.3 } else { 1.0 });
        let [x, y] = HIDE.center();
        canvas.line([x - 5.0, y + 0.5], [x + 5.0, y + 0.5], 1.0, ink(false));
        let [x, y] = CLOSE.center();
        let ink = ink(self.page.is_busy());
        canvas.line([x - 5.0, y - 5.0], [x + 5.0, y + 5.0], 1.1, ink);
        canvas.line([x - 5.0, y + 5.0], [x + 5.0, y - 5.0], 1.1, ink);
    }
}

fn arrange(fonts: &Fonts, page: &Page) -> Result<(Words, Words, Vec<Button>)> {
    let title = fonts.words(&page.title, TITLE_FONT, Some(WIDTH - 2.0 * MARGIN))?;
    let text = fonts.words(&page.text, TEXT_FONT, Some(WIDEST))?;
    let lines = text.size[1].min(TALLEST);
    let top = TOP + title.size[1] + 6.0 + lines + 20.0;
    let mut left = MARGIN;
    let mut buttons = Vec::new();
    for offer in &page.offers {
        let words = fonts.words(&offer.title, BUTTON_FONT, None)?;
        let width = words.size[0].ceil() + 36.0;
        buttons.push(Button {
            press: offer.press,
            is_main: buttons.is_empty() && offer.press != Press::Uninstall,
            words,
            at: Rect::new(left, top, width, BUTTON),
        });
        left += width + 10.0;
    }
    Ok((title, text, buttons))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Version;
    use crate::windows::setup::steps::pages::{self, Wish};

    #[test]
    fn everything_has_room_and_is_found_where_it_is_drawn() {
        let fonts = Fonts::new().unwrap();
        let version = |text| Version::read(text);
        let long = "Windows couldn't write a file, because another program holds it. ".repeat(4);
        let name = "ferris-code";
        let pages = [
            pages::welcome(name, version("0.10.0").unwrap(), None),
            pages::welcome(name, version("0.10.0").unwrap(), version("0.9.12")),
            pages::is_open(name),
            pages::done(name, Wish::Install),
            pages::done(name, Wish::Uninstall),
            pages::failed(&long),
        ];
        for page in pages {
            let scene = Scene::new(&fonts, page).unwrap();
            for (place, button) in scene.buttons.iter().enumerate() {
                assert_eq!(scene.spot(button.at.center()), Some(Spot::Offer(place)));
                assert!(button.at.left + button.at.width <= WIDTH - MARGIN);
                assert!(
                    button.at.top + BUTTON <= 0.62 * HEIGHT,
                    "{}",
                    scene.page.title
                );
            }
        }
    }

    #[test]
    fn enter_alone_never_uninstalls() {
        let fonts = Fonts::new().unwrap();
        let version = |text| Version::read(text).unwrap();
        let page = |theirs| pages::welcome("ferris-code", version("0.2.0"), theirs);
        let mut scene = Scene::new(&fonts, page(None)).unwrap();
        assert_eq!(scene.chosen(), Some(0));
        let newer = page(Some(version("0.3.0")));
        scene.change(&fonts, newer, 1.0).unwrap();
        assert_eq!(scene.chosen(), None);
        scene.focus_next(false);
        assert_eq!(scene.chosen(), Some(0));
    }

    #[test]
    fn it_cant_be_closed_at_work_and_tab_goes_around() {
        let fonts = Fonts::new().unwrap();
        let mut scene = Scene::new(&fonts, pages::done("ferris-code", Wish::Install)).unwrap();
        assert_eq!(scene.spot(CLOSE.center()), Some(Spot::Close));
        let mut seen = Vec::new();
        for back in [false, false, false, true] {
            scene.focus_next(back);
            seen.push(scene.focused.unwrap());
        }
        assert_eq!(seen, [0, 1, 0, 1]);
        let work = pages::at_work("ferris-code", Wish::Install);
        scene.change(&fonts, work, 1.0).unwrap();
        assert_eq!(scene.spot(CLOSE.center()), None);
        assert_eq!(scene.spot(HIDE.center()), Some(Spot::Hide));
        assert_eq!(scene.focused, None);
        assert_eq!(scene.chosen(), None);
    }
}
