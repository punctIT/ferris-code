use std::cmp::Reverse;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use agent::project::workspace::plain;
use common::{FolderAccess, SessionId, WorkspaceInfo};

use crate::consent::{TrustedFolders, known_name};
use crate::project::git::branches;

pub struct Used {
    pub folder: String,
    pub session: Option<(SessionId, Option<PathBuf>)>,
}

struct Found {
    folder: String,
    real: String,
    used: Option<u64>,
    sessions: Vec<SessionId>,
}

pub fn list(used: Vec<Used>, trusted: &TrustedFolders) -> Vec<WorkspaceInfo> {
    let mut found: Vec<Found> = Vec::new();
    let without_sessions = trusted.iter().map(|folder| Used {
        folder: plain(folder).display().to_string(),
        session: None,
    });
    for one in used.into_iter().chain(without_sessions) {
        let (session, file) = one.session.unzip();
        let when = file.flatten().as_deref().and_then(changed);
        let real = known_name(&one.folder);
        match found.iter_mut().find(|known| known.real == real) {
            Some(known) => {
                known.used = known.used.max(when);
                known.sessions.extend(session);
            }
            None => found.push(Found {
                folder: one.folder,
                real,
                used: when,
                sessions: session.into_iter().collect(),
            }),
        }
    }
    found.sort_by_cached_key(|one| (Reverse(one.used), one.real.to_lowercase()));
    let info = |one: Found| {
        let folder = Path::new(&one.folder);
        let access = trusted.access(folder);
        let is_trusted = access == FolderAccess::Trusted;
        WorkspaceInfo {
            access,
            is_listed: trusted.lists(folder),
            branch: is_trusted.then(|| branches::current(folder)).flatten(),
            used: one.used,
            sessions: one.sessions,
            folder: one.folder,
        }
    };
    found.into_iter().map(info).collect()
}

fn changed(session: &Path) -> Option<u64> {
    let changed = fs::metadata(session).ok()?.modified().ok()?;
    Some(changed.duration_since(UNIX_EPOCH).ok()?.as_secs())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::consent::Trust;
    use agent::fake::TestFolder;
    use std::time::{Duration, SystemTime};

    #[test]
    fn each_folder_is_there_once_the_last_used_first() {
        let test = TestFolder::new("workspaces");
        test.write("app/.git/HEAD", "ref: refs/heads/main\n");
        test.write("empty/a.txt", "");
        test.write("other/.git/HEAD", "ref: refs/heads/secret\n");
        let folder = |name: &str| test.path().join(name).display().to_string();
        let session = |id: u64, age: u64| {
            let name = &format!("{id}.jsonl");
            test.write(name, "");
            let file = fs::File::options().write(true).open(folder(name)).unwrap();
            let when = SystemTime::now() - Duration::from_secs(age);
            file.set_modified(when).unwrap();
            Some((SessionId(id), Some(PathBuf::from(folder(name)))))
        };
        let mut trust = Trust::load(None);
        trust.add(Path::new(&folder("app")));
        trust.add(Path::new(&folder("empty")));
        test.write("gone/a.txt", "");
        trust.add(Path::new(&folder("gone")));
        fs::remove_dir_all(folder("gone")).unwrap();
        let used = |name: &str, session| Used {
            folder: folder(name),
            session,
        };
        let all = vec![
            used("gone/", session(1, 900)),
            used("app", session(2, 500)),
            used("other", session(3, 100)),
            used("app/../app", session(4, 10)),
        ];
        let listed = list(all, &trust.trusted);
        let shown: Vec<_> = listed
            .iter()
            .map(|one| (one.folder.clone(), one.access, one.branch.as_deref()))
            .collect();
        let expected = [
            (folder("app"), FolderAccess::Trusted, Some("main")),
            (folder("other"), FolderAccess::Untrusted, None),
            (folder("gone/"), FolderAccess::Missing, None),
        ];
        assert_eq!(shown[..3], expected);
        assert!(listed[3].folder.ends_with("empty") && listed.len() == 4);
        assert!(listed[3].used.is_none() && listed[0].used > listed[1].used);
        let sessions = &listed[0].sessions;
        assert_eq!(sessions, &[SessionId(2), SessionId(4)]);
        let listed: Vec<bool> = listed.iter().map(|one| one.is_listed).collect();
        assert_eq!(listed, [true, false, true, true]);
    }
}
