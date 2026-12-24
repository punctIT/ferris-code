use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, BufReader, ErrorKind, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use agent::pictures::Album;
use agent::provider::ChatMessage;
use common::{
    Block, Choice, Letter, Message, MessageId, SessionId, SessionKind, SpentOn, SubagentState,
    TeamChange, TeamTask, Workspace, data,
};
use serde::{Deserialize, Serialize};

use crate::log;
use crate::sessions::wording;

const FORMAT: u32 = 1;
const ENDING: &str = "jsonl";
const MOST_LETTERS: usize = 300;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Header {
    format: u32,
    pub kind: SessionKind,
    pub title: String,
    pub workspace: Option<Workspace>,
    #[serde(default)]
    pub pinned: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<SessionId>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub aside: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub choice: Option<Choice>,
}

impl Header {
    pub fn new(kind: SessionKind, title: String, workspace: Option<Workspace>) -> Self {
        Self {
            format: FORMAT,
            kind,
            title,
            workspace,
            pinned: false,
            parent: None,
            aside: false,
            choice: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Record {
    Session(Header),
    Message {
        message: Message,
        history: Vec<ChatMessage>,
    },
    Removed(MessageId),
    Context(f32),
    Spent(Vec<SpentOn>),
    Letter(Letter),
    TeamTasks(TeamChange),
}

#[derive(Debug, Default, PartialEq)]
pub struct Talk {
    pub messages: Vec<(Message, Vec<ChatMessage>)>,
    pub context_used: f32,
    pub spent: Vec<SpentOn>,
    pub letters: Vec<Letter>,
    pub team_tasks: Vec<TeamTask>,
}

impl Talk {
    fn add(&mut self, record: Record) {
        match record {
            Record::Session(_) => {}
            Record::Message { message, history } => {
                let mut known = self.messages.iter_mut();
                match known.find(|(m, _)| m.id == message.id) {
                    Some(known) => *known = (message, history),
                    None => self.messages.push((message, history)),
                }
            }
            Record::Removed(id) => self.messages.retain(|(m, _)| m.id != id),
            Record::Context(used) => self.context_used = used,
            Record::Spent(spent) => self.spent = spent,
            Record::Letter(letter) => self.keep(letter),
            Record::TeamTasks(change) => change.apply(&mut self.team_tasks),
        }
    }

    pub fn keep(&mut self, letter: Letter) {
        self.letters.push(letter);
        let too_many = self.letters.len().saturating_sub(MOST_LETTERS);
        self.letters.drain(..too_many);
    }

    fn end_what_was_cut_off(&mut self) {
        let messages = self.messages.iter_mut();
        let blocks = messages.flat_map(|(message, _)| &mut message.blocks);
        let agents = blocks.filter_map(|block| match block {
            Block::Agent(agent) if !agent.state.is_over() => Some(agent),
            _ => None,
        });
        let mut any = false;
        for agent in agents {
            agent.state = SubagentState::Stopped;
            agent.doing = None;
            any = true;
        }
        for task in &mut self.team_tasks {
            any |= task.put_down();
        }
        if let Some((_, history)) = self.messages.last_mut().filter(|_| any) {
            history.push(wording::agents_stopped(&self.team_tasks));
        }
    }
}

pub struct Archive {
    folder: Option<PathBuf>,
    changes: Option<PathBuf>,
    pictures: Option<PathBuf>,
    last: u64,
}

impl Archive {
    pub fn new(data: Option<&Path>) -> Self {
        Self {
            folder: data.map(|data| data.join("sessions")),
            changes: data.map(|data| data.join("changes")),
            pictures: data.map(data::pictures_in),
            last: 0,
        }
    }

    pub fn path(&self, id: SessionId) -> Option<PathBuf> {
        let folder = self.folder.as_ref()?;
        Some(folder.join(format!("{}.{ENDING}", id.0)))
    }

    pub fn changes_of(&self, id: SessionId) -> Option<PathBuf> {
        Some(self.changes.as_ref()?.join(id.0.to_string()))
    }

    pub fn pasted(&self) -> Option<PathBuf> {
        Some(self.pictures.as_ref()?.join(data::PASTED))
    }

    pub fn forget_pasted(&self) {
        let _ = self.pasted().map(fs::remove_dir_all);
    }

    pub fn album_of(&self, id: SessionId) -> Album {
        Album::new(self.pictures.clone(), id.0)
    }

    fn forget_files(&self, id: SessionId) -> io::Result<()> {
        let pictures = self.pictures.as_ref().map(|p| p.join(id.0.to_string()));
        for folder in [self.changes_of(id), pictures].into_iter().flatten() {
            unless_missing(fs::remove_dir_all(folder))?;
        }
        Ok(())
    }

    pub fn list(&mut self) -> Vec<(SessionId, Header)> {
        let entries = self.folder.as_ref().and_then(|f| fs::read_dir(f).ok());
        let mut found: Vec<(SystemTime, SessionId, Header)> = Vec::new();
        for entry in entries.into_iter().flatten().flatten() {
            let path = entry.path();
            let Some(id) = id_of(&path) else {
                continue;
            };
            self.last = self.last.max(id.0);
            match header(&path) {
                Ok(header) => {
                    let changed = entry.metadata().and_then(|m| m.modified());
                    found.push((changed.unwrap_or(SystemTime::UNIX_EPOCH), id, header));
                }
                Err(err) => log::line(&format!("{} was skipped: {err}", path.display())),
            }
        }
        found.sort_by_key(|(changed, id, _)| std::cmp::Reverse((*changed, *id)));
        found.into_iter().map(|(_, id, h)| (id, h)).collect()
    }

    pub fn create(&mut self, header: &Header) -> (SessionId, io::Result<()>) {
        loop {
            self.last += 1;
            let id = SessionId(self.last);
            let Some(path) = self.path(id) else {
                return (id, Ok(()));
            };
            match start(&path, header) {
                Err(err) if err.kind() == ErrorKind::AlreadyExists => {}
                result => return (id, result.and_then(|()| self.forget_files(id))),
            }
        }
    }

    pub fn update(&self, id: SessionId, header: &Header) -> io::Result<()> {
        let Some(path) = self.path(id) else {
            return Ok(());
        };
        let old = File::open(&path)?;
        let changed = old.metadata()?.modified();
        let mut rest = BufReader::new(old);
        rest.read_until(b'\n', &mut Vec::new())?;
        let fresh = path.with_extension("new");
        let mut file = File::create(&fresh)?;
        file.write_all(&line(&Record::Session(header.clone()))?)?;
        io::copy(&mut rest, &mut file)?;
        if let Ok(changed) = changed {
            file.set_modified(changed)?;
        }
        drop((file, rest));
        fs::rename(fresh, path)
    }

    pub fn delete(&self, id: SessionId) -> io::Result<()> {
        unless_missing(self.path(id).map_or(Ok(()), fs::remove_file))?;
        self.forget_files(id)
    }

    pub fn append(&self, id: SessionId, record: &Record) -> io::Result<()> {
        let Some(path) = self.path(id) else {
            return Ok(());
        };
        let mut file = OpenOptions::new().read(true).append(true).open(path)?;
        let mut line = line(record)?;
        if !ends_cleanly(&mut file)? {
            line.insert(0, b'\n');
        }
        file.write_all(&line)
    }

    pub fn read(&self, id: SessionId) -> io::Result<Talk> {
        let mut talk = Talk::default();
        let Some(path) = self.path(id) else {
            return Ok(talk);
        };
        for line in BufReader::new(File::open(path)?).split(b'\n') {
            if let Ok(record) = serde_json::from_slice(&line?) {
                talk.add(record);
            }
        }
        talk.end_what_was_cut_off();
        Ok(talk)
    }
}

fn unless_missing(removed: io::Result<()>) -> io::Result<()> {
    removed.or_else(|err| match err.kind() {
        ErrorKind::NotFound => Ok(()),
        _ => Err(err),
    })
}

fn id_of(path: &Path) -> Option<SessionId> {
    if path.extension()? != ENDING {
        return None;
    }
    path.file_stem()?.to_str()?.parse().ok().map(SessionId)
}

fn header(path: &Path) -> io::Result<Header> {
    let mut first = Vec::new();
    BufReader::new(File::open(path)?).read_until(b'\n', &mut first)?;
    match serde_json::from_slice(&first)? {
        Record::Session(header) if header.format == FORMAT => Ok(header),
        Record::Session(_) => Err(io::Error::other("it was made by another version")),
        _ => Err(io::Error::other("it doesn't start like a session")),
    }
}

fn line(record: &Record) -> io::Result<Vec<u8>> {
    let mut line = serde_json::to_vec(record)?;
    line.push(b'\n');
    Ok(line)
}

fn start(path: &Path, header: &Header) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let mut file = OpenOptions::new().write(true).create_new(true).open(path)?;
    file.write_all(&line(&Record::Session(header.clone()))?)
}

fn ends_cleanly(file: &mut File) -> io::Result<bool> {
    if file.metadata()?.len() == 0 {
        return Ok(true);
    }
    let mut last = [0];
    file.seek(SeekFrom::End(-1))?;
    file.read_exact(&mut last)?;
    Ok(last[0] == b'\n')
}

#[cfg(test)]
mod tests {
    use super::*;
    use agent::fake::TestFolder;

    fn header(title: &str) -> Header {
        Header::new(SessionKind::Chat, title.into(), None)
    }

    fn said(id: u64, text: &str) -> Record {
        Record::Message {
            message: Message::user(MessageId(id), text),
            history: vec![ChatMessage::user(text)],
        }
    }

    fn texts(talk: &Talk) -> Vec<String> {
        talk.messages.iter().map(|(m, _)| m.plain_text()).collect()
    }

    #[test]
    fn a_session_is_read_back() {
        let folder = TestFolder::new("archive");
        let mut archive = Archive::new(Some(folder.path()));
        assert!(archive.list().is_empty());
        let (first, saved) = archive.create(&header("First"));
        saved.unwrap();
        for record in [
            said(1, "one\nțwo"),
            said(2, "gone"),
            Record::Removed(MessageId(2)),
            said(3, "three"),
            Record::Context(0.25),
        ] {
            archive.append(first, &record).unwrap();
        }

        let mut again = Archive::new(Some(folder.path()));
        assert_eq!(again.list(), [(first, header("First"))]);
        let talk = again.read(first).unwrap();
        assert_eq!(texts(&talk), ["one\nțwo", "three"]);
        assert_eq!(talk.context_used, 0.25);
        let (second, _) = again.create(&header("Second"));
        assert!(second > first);
    }

    #[test]
    fn a_new_name_changes_nothing_else() {
        let folder = TestFolder::new("archive-rename");
        let mut archive = Archive::new(Some(folder.path()));
        let (old, _) = archive.create(&header("Old"));
        archive.append(old, &said(1, "one")).unwrap();
        let long_ago = SystemTime::now() - std::time::Duration::from_secs(5000);
        let path = archive.path(old).unwrap();
        let file = OpenOptions::new().append(true).open(&path).unwrap();
        file.set_modified(long_ago).unwrap();
        drop(file);
        let (newer, _) = archive.create(&header("Newer"));
        let mut renamed = header("Renamed");
        renamed.pinned = true;
        archive.update(old, &renamed).unwrap();
        assert_eq!(texts(&archive.read(old).unwrap()), ["one"]);
        let list = Archive::new(Some(folder.path())).list();
        assert_eq!(list, [(newer, header("Newer")), (old, renamed)]);

        archive.delete(old).unwrap();
        archive.delete(old).unwrap();
        assert_eq!(Archive::new(Some(folder.path())).list().len(), 1);
    }

    #[test]
    fn a_line_cut_by_a_crash_costs_only_itself() {
        let folder = TestFolder::new("archive-crash");
        let mut archive = Archive::new(Some(folder.path()));
        let (id, _) = archive.create(&header("Crash"));
        archive.append(id, &said(1, "whole")).unwrap();
        let path = archive.path(id).unwrap();
        let mut file = OpenOptions::new().append(true).open(path).unwrap();
        file.write_all(b"{\"message\":{\"mess").unwrap();
        archive.append(id, &said(2, "after")).unwrap();
        assert_eq!(texts(&archive.read(id).unwrap()), ["whole", "after"]);
    }

    #[test]
    fn strange_files_are_skipped_and_never_overwritten() {
        let folder = TestFolder::new("archive-strange");
        let sessions = folder.path().join("sessions");
        fs::create_dir_all(&sessions).unwrap();
        fs::write(sessions.join("1.jsonl"), "not json\n").unwrap();
        fs::write(sessions.join("notes.txt"), "mine").unwrap();
        let mut unlisted = Archive::new(Some(folder.path()));
        let (id, saved) = unlisted.create(&header("New"));
        saved.unwrap();
        assert_eq!(id, SessionId(2));
        let mut archive = Archive::new(Some(folder.path()));
        assert_eq!(archive.list(), [(id, header("New"))]);
        let kept = fs::read_to_string(sessions.join("1.jsonl")).unwrap();
        assert_eq!(kept, "not json\n");
    }
}
