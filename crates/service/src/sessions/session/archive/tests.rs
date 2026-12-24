use agent::fake::TestFolder;

use super::*;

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
