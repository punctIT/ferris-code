use crate::Version;
use crate::windows::TERMINAL_EXE;

const STAYS: &str = "Your conversations and settings stay on this computer.";
const ONLY_YOU: &str = "Only for you, so Windows won't ask for an administrator.";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Press {
    Install,
    Uninstall,
    CloseIt,
    TryAgain,
    Start,
    Leave,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wish {
    Install,
    Uninstall,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mood {
    Greets,
    CarriesIn,
    CarriesOut,
    Cheers,
    Puzzles,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    pub title: String,
    pub text: String,
    pub offers: Vec<Offer>,
    pub mood: Mood,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Offer {
    pub press: Press,
    pub title: String,
}

impl Page {
    fn new(mood: Mood, title: String, text: impl Into<String>) -> Self {
        Self {
            title,
            text: text.into(),
            offers: Vec::new(),
            mood,
        }
    }

    fn offer(mut self, press: Press, title: impl Into<String>) -> Self {
        self.offers.push(Offer {
            press,
            title: title.into(),
        });
        self
    }

    pub fn is_busy(&self) -> bool {
        matches!(self.mood, Mood::CarriesIn | Mood::CarriesOut)
    }
}

pub fn welcome(name: &str, ours: Version, theirs: Option<Version>) -> Page {
    let greets = |title, text: &str| Page::new(Mood::Greets, title, text);
    let Some(theirs) = theirs else {
        return greets(format!("Install {name} {ours}"), ONLY_YOU).offer(Press::Install, "Install");
    };
    let page = if theirs > ours {
        let text = format!("{theirs} is installed, and this is {ours}.");
        greets(format!("You have a newer {name}"), &text)
    } else if theirs == ours {
        let title = format!("{name} {ours} is installed");
        greets(title, STAYS).offer(Press::Install, "Install again")
    } else {
        let title = format!("Update {name} to {ours}");
        let text = format!("You have {theirs}. {STAYS}");
        greets(title, &text).offer(Press::Install, "Update")
    };
    page.offer(Press::Uninstall, "Uninstall")
}

pub fn is_open(name: &str) -> Page {
    let text = "An agent that is at work stops when it closes.";
    Page::new(Mood::Greets, format!("{name} is open"), text)
        .offer(Press::CloseIt, "Close it and go on")
}

pub fn at_work(name: &str, wish: Wish) -> Page {
    match wish {
        Wish::Install => Page::new(Mood::CarriesIn, format!("Installing {name}"), ""),
        Wish::Uninstall => Page::new(Mood::CarriesOut, format!("Uninstalling {name}"), ""),
    }
}

pub fn done(name: &str, wish: Wish) -> Page {
    match wish {
        Wish::Install => {
            let text = format!(
                "You find it in the Start menu. In a new terminal, type {}.",
                TERMINAL_EXE.trim_end_matches(".exe")
            );
            Page::new(Mood::Cheers, format!("{name} is ready"), text)
                .offer(Press::Start, format!("Start {name}"))
                .offer(Press::Leave, "Close")
        }
        Wish::Uninstall => {
            let text = format!("{STAYS} To forget them too, delete the folder %APPDATA%\\{name}.");
            Page::new(Mood::Greets, format!("{name} is uninstalled"), text)
                .offer(Press::Leave, "Close")
        }
    }
}

pub fn failed(why: &str) -> Page {
    Page::new(Mood::Puzzles, "It didn't work".into(), why)
        .offer(Press::TryAgain, "Try again")
        .offer(Press::Leave, "Close")
}

pub fn not_whole(why: &str) -> Page {
    Page::new(Mood::Puzzles, "It didn't work".into(), why).offer(Press::Leave, "Close")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_page_knows_what_is_installed() {
        let version = |text: &str| Version::read(text).unwrap();
        let offers = |theirs: Option<&str>| {
            let page = welcome("ferris-code", version("0.2.0"), theirs.map(version));
            let offers = page.offers.into_iter();
            offers.map(|offer| offer.title).collect::<Vec<_>>()
        };
        assert_eq!(offers(None), ["Install"]);
        assert_eq!(offers(Some("0.1.9")), ["Update", "Uninstall"]);
        assert_eq!(offers(Some("0.2.0")), ["Install again", "Uninstall"]);
        assert_eq!(offers(Some("0.10.0")), ["Uninstall"]);
    }

    #[test]
    fn only_the_pages_at_work_have_no_way_out() {
        for wish in [Wish::Install, Wish::Uninstall] {
            assert!(at_work("ferris-code", wish).is_busy());
            assert!(at_work("ferris-code", wish).offers.is_empty());
            let last = done("ferris-code", wish);
            assert!(!last.is_busy());
            assert!(last.offers.iter().any(|offer| offer.press == Press::Leave));
        }
    }
}
