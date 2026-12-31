use ::common::client::words::elapsed;
use ::common::{Effort, FolderAccess, PermissionMode, SessionKind, SessionSummary};
use appcui::prelude::*;

use crate::desk::{Action, Desk, Dialog};
use crate::text::width::{clean, width_of};

const AROUND: u32 = 7;
const LOWEST: u32 = 12;
const WIDTH: u32 = 84;
const INSIDE: usize = 74;
const NAMES: (usize, usize) = (20, 52);

#[derive(ListItem)]
pub struct Entry {
    #[Column(name: "&Name", width: 20, align: Left)]
    name: String,
    #[Column(name: "&About", width: 20, align: Left)]
    about: String,
    action: Action,
}

#[ModalWindow(events = ListViewEvents<Entry> + WindowEvents, response = Action)]
struct Picker {
    list: Handle<ListView<Entry>>,
}

pub fn pick(title: &str, entries: Vec<Entry>, room: u32) -> Option<Action> {
    Picker::new(title, entries, room).show()
}

impl Picker {
    fn new(title: &str, entries: Vec<Entry>, room: u32) -> Self {
        let height = (entries.len() as u32 + AROUND)
            .max(LOWEST)
            .min(room.max(LOWEST));
        let mut picker = Self {
            base: ModalWindow::with_type(
                title,
                Layout::aligned(Alignment::Center, WIDTH, height),
                window::Flags::None,
                window::Type::Rounded,
                window::Background::Normal,
            ),
            list: Handle::None,
        };
        let mut list = listview!(
            "Entry, l:1, t:1, r:1, b:1, view: Details, flags: ScrollBars+SearchBar+NoSelection, tsm: 1, lsm: 1"
        );
        let names = entries.iter().map(|entry| width_of(&entry.name)).max();
        let names = names
            .unwrap_or_default()
            .saturating_add(3)
            .clamp(NAMES.0, NAMES.1);
        let columns = [("&Name", names), ("&About", INSIDE - names)];
        for (place, (name, width)) in columns.into_iter().enumerate() {
            if let Some(column) = list.column_mut(place) {
                *column = Column::new(name, width as u8, TextAlignment::Left);
            }
        }
        list.add_items(entries);
        picker.list = picker.add(list);
        picker
    }
}

impl ListViewEvents<Entry> for Picker {
    fn on_item_action(
        &mut self,
        handle: Handle<ListView<Entry>>,
        index: usize,
    ) -> EventProcessStatus {
        let list = self.control(handle);
        let action = list.and_then(|list| Some(list.item(index)?.action.clone()));
        if let Some(action) = action {
            self.exit_with(action);
        }
        EventProcessStatus::Processed
    }
}

impl WindowEvents for Picker {}

pub fn models(desk: &Desk) -> Vec<Entry> {
    let now = desk.choice().model;
    let name_of = |kind| {
        let provider = desk.store.provider(kind);
        provider.map_or_else(String::new, |provider| provider.name.clone())
    };
    let mut entries: Vec<Entry> = Vec::new();
    for model in desk.store.models.iter().filter(|model| model.available) {
        let note = match (&model.note, model.uses_tools) {
            (Some(note), _) => note.as_str(),
            (None, false) if !model.draws && !desk.is_chat() => "Only talks, can't change files",
            _ => "",
        };
        let about = [name_of(model.provider).as_str(), note]
            .into_iter()
            .filter(|words| !words.is_empty())
            .collect::<Vec<_>>()
            .join(" · ");
        let is_now = model.id == now;
        let entry = Entry {
            name: marked(&model.name, is_now),
            about,
            action: Action::ChooseModel(model.id.clone()),
        };
        let place = if is_now { 0 } else { entries.len() };
        entries.insert(place, entry);
    }
    entries.push(Entry {
        name: marked("Connect another provider…", false),
        about: "Add a key or sign in".into(),
        action: Action::Ask(Dialog::Providers),
    });
    entries
}

pub fn modes(desk: &Desk) -> Vec<Entry> {
    let now = desk.choice().mode;
    let entry = |mode: PermissionMode| Entry {
        name: marked(mode.label(), mode == now),
        about: about(mode).to_owned(),
        action: Action::SetMode(mode),
    };
    PermissionMode::ALL.into_iter().map(entry).collect()
}

pub fn efforts(desk: &Desk) -> Vec<Entry> {
    let choice = desk.choice();
    let Some(model) = desk.store.model(&choice.model) else {
        return Vec::new();
    };
    let now = choice.effort_of(model.thinking, &model.efforts);
    let entry = |effort: &Effort| Entry {
        name: marked(effort.label(), Some(*effort) == now),
        about: String::new(),
        action: Action::ChooseEffort(Some(*effort)),
    };
    model.efforts.iter().map(entry).collect()
}

fn marked(name: &str, is_now: bool) -> String {
    let sign = if is_now { "●" } else { " " };
    format!("{sign} {name}")
}

fn about(mode: PermissionMode) -> &'static str {
    match mode {
        PermissionMode::AskBeforeEdits => "It asks before it changes a file or runs a command",
        PermissionMode::AutoAcceptEdits => "It changes files by itself and asks before commands",
        PermissionMode::Plan => "It only reads, then shows you a plan",
        PermissionMode::FullAuto => "It works to the end without asking you anything",
    }
}

pub fn sessions(desk: &Desk) -> Vec<Entry> {
    let entry = |session: &SessionSummary| {
        let place = match session.kind {
            SessionKind::Chat => "chat".to_owned(),
            SessionKind::Code => session.group_label(),
        };
        Entry {
            name: marked(&clean(&session.title), desk.shown == Some(session.id)),
            about: match session.activity {
                activity if activity.is_busy() => format!("{place} · at work"),
                _ => place,
            },
            action: Action::Open(session.id),
        }
    };
    desk.store.conversations().map(entry).collect()
}

pub fn folders(desk: &Desk) -> Vec<Entry> {
    let any = Entry {
        name: "Choose another folder…".into(),
        about: String::new(),
        action: Action::Ask(Dialog::AnyFolder),
    };
    let none = Entry {
        name: "No folder".into(),
        about: "Only talk".into(),
        action: Action::LeaveFolder,
    };
    let mut entries = vec![any, none];
    let known = desk.store.workspaces.iter().flatten();
    let known = known.filter(|known| known.access != FolderAccess::Missing);
    entries.extend(known.map(|known| Entry {
        name: known.folder.clone(),
        about: known.used.map_or_else(String::new, used),
        action: Action::OpenFolder(known.folder.clone()),
    }));
    entries
}

fn used(seconds: u64) -> String {
    format!("{} ago", elapsed(seconds))
}
