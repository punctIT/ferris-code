use appcui::prelude::*;

use crate::app::window::main;
use crate::desk::{Action, Command, Desk, Panel};
use crate::panels::sessions;
use crate::text::width::{clean, cut};

const MENUS: usize = 40;

pub enum Pressed {
    Does(Action),
    Turns(Panel),
}

macro_rules! same {
    ($command:expr, $($name:ident)*) => {
        match $command {
            $(main::Commands::$name => Pressed::Does(Action::Run(Command::$name)),)*
            main::Commands::Left => Pressed::Turns(Panel::Sessions),
            main::Commands::Right => Pressed::Turns(Panel::Details),
            main::Commands::Swap => Pressed::Does(Action::SwapKind),
            main::Commands::Thoughts => Pressed::Does(Action::ShowThinking),
        }
    };
}

pub fn pressed(command: main::Commands) -> Pressed {
    same!(command,
        New Sessions Chat Code Folder Model Effort Thinking Mode Rename Pin Btw Team Copy Compact Changes
        Delete Agents Skills Mcp Providers Usage Theme Motion Help Quit)
}

pub fn keys(bar: &mut CommandBar, desk: &Desk) {
    bar.set(key!("F1"), "Help   ", main::Commands::Help);
    if desk.shown.is_some() {
        bar.set(key!("F2"), "New   ", main::Commands::New);
    } else if !desk.is_chat() {
        bar.set(key!("F2"), "Folder   ", main::Commands::Folder);
    }
    bar.set(key!("F3"), "Find   ", main::Commands::Sessions);
    bar.set(key!("F4"), "Model   ", main::Commands::Model);
    if !desk.is_chat() {
        bar.set(key!("F5"), "Mode   ", main::Commands::Mode);
    }
    let name = if desk.is_chat() { "Code" } else { "Chat" };
    let (sign, _) = sessions::news(desk, desk.other_kind());
    bar.set(key!("F6"), &format!("{name} {sign}"), main::Commands::Swap);
}

pub struct Bar {
    menus: [Handle<appbar::MenuButton>; 4],
    place: Handle<appbar::Label>,
}

impl Bar {
    pub fn new(bar: &mut AppBar) -> Self {
        let session = menu!(
            "class:Main, items=[
                {'&New session',F2,cmd:New},
                {'&Find a session',F3,cmd:Sessions},
                {'Chat &or code',F6,cmd:Swap},
                {'Choose a &folder',cmd:Folder},
                {-},
                {'&Rename',cmd:Rename},
                {'&Pin or unpin',cmd:Pin},
                {'&Copy as Markdown',cmd:Copy},
                {'&Summarize it',cmd:Compact},
                {'&Delete',cmd:Delete},
                {-},
                {'&Quit',Ctrl+Q,cmd:Quit}
            ]"
        );
        let work = menu!(
            "class:Main, items=[
                {'&Model',F4,cmd:Model},
                {'&Effort',cmd:Effort},
                {'&Think first',cmd:Thinking},
                {'What it &asks you',F5,cmd:Mode},
                {-},
                {'Ask on the &side',cmd:Btw},
                {'&Changed files',F7,cmd:Changes},
                {'&Team messages',cmd:Team}
            ]"
        );
        let settings = menu!(
            "class:Main, items=[
                {'&Providers and keys',cmd:Providers},
                {'&Usage',cmd:Usage},
                {'&MCP servers',cmd:Mcp},
                {'&Agents',cmd:Agents},
                {'&Skills',cmd:Skills}
            ]"
        );
        let view = menu!(
            "class:Main, items=[
                {'&Sessions panel',F8,cmd:Left},
                {'&Details panel',F9,cmd:Right},
                {'&Thoughts',Ctrl+T,cmd:Thoughts},
                {-},
                {'Dark or &light',cmd:Theme},
                {'&Ferris moves or rests',cmd:Motion},
                {-},
                {'&Help',F1,cmd:Help}
            ]"
        );
        let mut add = |name: &str, menu, order| {
            bar.add(appbar::MenuButton::new(
                name,
                menu,
                order,
                appbar::Side::Left,
            ))
        };
        let menus = [
            add("&Session", session, 1),
            add("&Work", work, 2),
            add("Se&ttings", settings, 3),
            add("&View", view, 4),
        ];
        let place = bar.add(appbar::Label::new("", 1, appbar::Side::Right));
        Self { menus, place }
    }

    pub fn show(&self, bar: &mut AppBar) {
        for menu in self.menus {
            bar.show(menu);
        }
        bar.show(self.place);
    }

    pub fn write(&self, bar: &mut AppBar, text: &str) {
        if let Some(label) = bar.get_mut(self.place) {
            label.set_caption(text);
        }
    }
}

pub fn place_of(desk: &Desk, width: usize) -> String {
    let session = desk.session();
    let folder = desk.place().map(|workspace| {
        let name = workspace.short_name();
        let name = name.trim_end_matches('/');
        let branch = workspace.branch.as_deref();
        branch.map_or(name.to_owned(), |branch| format!("{name} · {branch}"))
    });
    let folder = folder.or_else(|| desk.is_chat().then(|| "chat".to_owned()));
    let title = session.filter(|_| !desk.shows_sessions);
    let title = title.map(|session| clean(&session.title));
    let words: Vec<String> = title.into_iter().chain(folder).collect();
    let words = match words.is_empty() {
        true => "ferris-code".to_owned(),
        false => words.join("  ·  "),
    };
    format!(" {}  ", cut(&words, width.saturating_sub(MENUS)))
}
