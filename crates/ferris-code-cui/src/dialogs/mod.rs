mod asking;
mod choosing;
mod naming;
mod pages;
mod provider;
mod reading;
mod typing;

use crate::desk::{Action, Desk, Dialog, Shared};
use crate::dialogs::asking::{Question, ask};
use crate::dialogs::choosing::{Entry, efforts, folders, models, modes, pick, sessions};
use crate::dialogs::pages::{changes, help, prompts, running, team, usage};
use crate::dialogs::reading::Tall;
use crate::text::Row;
use appcui::dialogs::{Location, SelectFolderDialogFlags, select_folder};

pub fn open(dialog: Dialog, desk: &Shared) {
    desk.write().dialogs += 1;
    let action = show(dialog, desk);
    desk.write().dialogs -= 1;
    if let Some(action) = action {
        desk.wish(action);
    }
}

fn show(dialog: Dialog, desk: &Shared) -> Option<Action> {
    let read = |title: &str, source: fn(&Desk, usize) -> Vec<Row>| {
        reading::read(desk, title, Tall::AsItsWords, Box::new(source));
        None
    };
    let choose = |title: &str, entries: fn(&Desk) -> Vec<Entry>| {
        let (entries, room) = {
            let desk = desk.read();
            (entries(&desk), desk.room)
        };
        pick(title, entries, room)
    };
    match dialog {
        Dialog::Models => choose("Choose a model", models),
        Dialog::Sessions => choose("Find a session", sessions),
        Dialog::Folder => choose("Choose a folder to work in", folders),
        Dialog::AnyFolder => {
            let flags = SelectFolderDialogFlags::None;
            let folder = select_folder("Choose a folder", Location::Current, flags)?;
            Some(Action::OpenFolder(folder.display().to_string()))
        }
        Dialog::Efforts => {
            if efforts(&desk.read()).is_empty() {
                return Some(Action::Say("This model has only one way to work."));
            }
            choose("How hard it works", efforts)
        }
        Dialog::Modes => choose("What it asks you about", modes),
        Dialog::Trust(workspace) => ask(Question::trust(&workspace)).map(|yes| {
            if yes {
                Action::Trust(workspace)
            } else {
                Action::LeaveFolder
            }
        }),
        Dialog::FullAuto => yes(Question::full_auto(), Action::UseFullAuto),
        Dialog::Delete(session, title) => {
            let is_aside = desk.read().store.session(session).is_some_and(|s| s.aside);
            yes(Question::delete(&title, is_aside), Action::Delete(session))
        }
        Dialog::Undo(message, files) => yes(Question::undo(files), Action::Undo(message)),
        Dialog::Rename(session, title) => {
            let title = naming::name(&title)?;
            Some(Action::Rename(session, title))
        }
        Dialog::Leave => {
            let stops_work = {
                let desk = desk.read();
                desk.runs_the_service() && desk.anyone_at_work()
            };
            if !stops_work || ask(Question::leave())? {
                desk.write().leaves = true;
            }
            None
        }
        Dialog::Provider(kind) => {
            provider::edit(desk, kind);
            None
        }
        Dialog::Process(process) => {
            let source = move |desk: &Desk, width| running::process(desk, process, width);
            reading::read(desk, "Process", Tall::AsTheScreen, Box::new(source));
            None
        }
        Dialog::Plan(session, plan) => {
            let source = move |desk: &Desk, width| running::plan(desk, session, plan, width);
            reading::read(desk, "The plan", Tall::AsTheScreen, Box::new(source));
            None
        }
        Dialog::Providers => read("Providers", provider::list),
        Dialog::Usage => read("Usage", usage::rows),
        Dialog::Agents => read("Agents", prompts::agents),
        Dialog::Skills => read("Skills", prompts::skills),
        Dialog::Servers => read("MCP servers", prompts::servers),
        Dialog::Team => read("Agents and their messages", team::rows),
        Dialog::Changes => read("Changed files", changes::rows),
        Dialog::Help => read("Help", help::rows),
    }
}

fn yes(question: Question, action: Action) -> Option<Action> {
    ask(question)?.then_some(action)
}
