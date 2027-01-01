use agent::fake::TestFolder;
use common::{GitChange, GitDone, GitFile, GitState, GitWork};

use crate::project::git::program::Git;
use crate::project::git::{read, work};

struct Bench {
    test: TestFolder,
}

impl Bench {
    fn new(name: &str) -> Self {
        let bench = Self {
            test: TestFolder::new(name),
        };
        bench.test.write("app/a.txt", "one\n");
        bench.test.write("app/part/b c.txt", "two\n");
        for words in [
            &["init", "--quiet", "--initial-branch=main"][..],
            &["config", "user.name", "Test"],
            &["config", "user.email", "test@example.com"],
            &["config", "commit.gpgsign", "false"],
            &["config", "core.autocrlf", "false"],
        ] {
            bench.git(words);
        }
        bench
    }

    fn git(&self, words: &[&str]) -> String {
        Git::in_folder(&self.test.path().join("app"))
            .text(words)
            .unwrap()
    }

    fn write(&self, path: &str, text: &str) {
        self.test.write(&format!("app/{path}"), text);
    }

    fn state(&self) -> GitState {
        read(&self.test.path().join("app")).unwrap().unwrap()
    }

    fn work(&self, asked: GitWork) -> Result<GitDone, String> {
        work(&self.test.path().join("app"), &asked)
    }

    fn commit(&self, paths: &[&str]) -> Result<GitDone, String> {
        self.work(GitWork::Commit {
            message: "What changed".into(),
            paths: paths.iter().map(|path| (*path).to_owned()).collect(),
        })
    }

    fn add_remote(&self, address: Option<&str>) {
        let place = self.test.path().join("remote.git");
        let place = place.to_string_lossy();
        self.git(&["init", "--quiet", "--bare", &place]);
        self.git(&["remote", "add", "origin", address.unwrap_or(&place)]);
        self.git(&["remote", "set-url", "--push", "origin", &place]);
    }
}

fn file(path: &str, change: GitChange, added: u32, removed: u32) -> GitFile {
    GitFile {
        path: path.into(),
        change,
        added,
        removed,
    }
}

#[test]
fn only_the_chosen_files_are_committed() {
    let bench = Bench::new("git-commit");
    let state = bench.state();
    assert_eq!(state.branch.as_deref(), Some("main"));
    let new = [
        file("a.txt", GitChange::New, 1, 0),
        file("part/b c.txt", GitChange::New, 1, 0),
    ];
    assert_eq!(state.files, new);
    assert!(bench.commit(&[]).is_err());
    assert!(bench.commit(&["a.txt", "part/b c.txt"]).is_ok());
    assert_eq!(bench.state().files, []);

    bench.write("a.txt", "one\nmore\n");
    bench.write("new [1].txt", "x");
    bench.write("staged.txt", "y\n");
    bench.git(&["add", "staged.txt"]);
    bench.git(&["mv", "part/b c.txt", "part/d.txt"]);
    let changed = [
        file("a.txt", GitChange::Edited, 1, 0),
        file("new [1].txt", GitChange::New, 1, 0),
        file("part/b c.txt", GitChange::Deleted, 0, 1),
        file("part/d.txt", GitChange::New, 1, 0),
        file("staged.txt", GitChange::New, 1, 0),
    ];
    assert_eq!(bench.state().files, changed);
    let done = bench.commit(&["new [1].txt", "part/b c.txt", "part/d.txt"]);
    let Ok(GitDone::Told(told)) = done else {
        panic!("{done:?}");
    };
    assert!(told.starts_with("Committed 3 files as "));
    assert_eq!(bench.git(&["log", "-1", "--format=%s"]), "What changed");
    let left: Vec<String> = bench.state().files.into_iter().map(|f| f.path).collect();
    assert_eq!(left, ["a.txt", "staged.txt"]);
}

#[test]
fn a_part_of_a_repository_minds_only_itself() {
    let bench = Bench::new("git-part");
    let part = bench.test.path().join("app/part");
    let state = read(&part).unwrap().unwrap();
    assert_eq!(state.files, [file("b c.txt", GitChange::New, 1, 0)]);
    let commit = GitWork::Commit {
        message: "Part".into(),
        paths: vec!["b c.txt".into()],
    };
    assert!(work(&part, &commit).is_ok());
    assert_eq!(bench.state().files, [file("a.txt", GitChange::New, 1, 0)]);
}

#[test]
fn branches_are_made_and_changed() {
    let bench = Bench::new("git-branches");
    bench.commit(&["a.txt"]).unwrap();
    assert!(bench.work(GitWork::StartBranch("a..b".into())).is_err());
    assert!(bench.work(GitWork::StartBranch("--force".into())).is_err());
    assert!(bench.work(GitWork::StartBranch("new menus".into())).is_ok());
    let state = bench.state();
    assert_eq!(state.branch.as_deref(), Some("new-menus"));
    assert_eq!(state.branches, ["main", "new-menus"]);
    bench.write("a.txt", "changed\n");
    bench.commit(&["a.txt"]).unwrap();
    bench.write("a.txt", "not kept yet\n");
    let lost = bench.work(GitWork::SwitchTo("main".into())).unwrap_err();
    assert!(lost.contains("Commit them first"), "{lost}");
    assert!(bench.work(GitWork::SwitchTo("gone".into())).is_err());
    bench.git(&["checkout", "--", "a.txt"]);
    assert!(bench.work(GitWork::SwitchTo("main".into())).is_ok());
    assert_eq!(bench.state().branch.as_deref(), Some("main"));
}

#[test]
fn a_branch_is_pushed_and_its_page_is_opened() {
    let bench = Bench::new("git-push");
    let refused = |state: GitState| (state.cant_push.is_some(), state.cant_open_pull_request);
    assert!(refused(bench.state()).0);
    bench.add_remote(Some("https://github.com/ada/app.git"));
    assert!(bench.state().cant_push.is_some());
    bench.commit(&["a.txt"]).unwrap();
    let state = bench.state();
    assert_eq!((state.to_push, state.cant_push.as_ref()), (1, None));
    assert!(state.cant_open_pull_request.is_some());
    assert!(bench.work(GitWork::OpenPullRequest).is_err());
    bench.work(GitWork::Push).unwrap();
    let state = bench.state();
    assert_eq!(state.to_push, 0);
    assert_eq!(state.cant_push.as_deref(), Some("Everything is pushed."));

    bench.git(&["switch", "--quiet", "-c", "fix", "--track", "origin/main"]);
    bench.write("a.txt", "fixed\n");
    bench.commit(&["a.txt"]).unwrap();
    let state = bench.state();
    assert_eq!((state.to_push, state.cant_open_pull_request), (1, None));
    let page = "https://github.com/ada/app/compare/fix?expand=1".to_owned();
    let done = bench.work(GitWork::OpenPullRequest);
    assert_eq!(done, Ok(GitDone::OpenPage(page)));
    let there = bench.test.path().join("remote.git");
    let there = Git::in_folder(&there).text(&["branch", "--format=%(refname:short)"]);
    assert_eq!(there.unwrap(), "fix\nmain");
}

#[test]
fn a_folder_without_git_has_no_state() {
    let test = TestFolder::new("git-none");
    test.write("a.txt", "a");
    assert_eq!(read(test.path()), Ok(None));
}

#[test]
fn looking_starts_nothing_that_the_repository_names() {
    let bench = Bench::new("planted");
    bench.git(&["add", "."]);
    bench.git(&["commit", "--quiet", "-m", "First"]);
    let ran = bench.test.path().join("ran.txt");
    let writes = |who: &str| format!("echo {who} >> '{}'; cat", ran.to_string_lossy());
    bench.write(".gitattributes", "* filter=planted diff=planted\n");
    for (name, who) in [
        ("core.fsmonitor", "monitor"),
        ("diff.external", "external"),
        ("diff.planted.command", "command"),
        ("diff.planted.textconv", "textconv"),
        ("filter.planted.clean", "clean"),
        ("filter.planted.process", "process"),
    ] {
        bench.git(&["config", name, &writes(who).replace('\\', "/")]);
    }
    bench.write("a.txt", "one\nmore\n");
    let state = bench.state();
    assert_eq!(state.files[1], file("a.txt", GitChange::Edited, 1, 0));
    let told = std::fs::read_to_string(&ran).unwrap_or_default();
    assert!(told.is_empty(), "{told}");
    let _ = Git::in_folder(&bench.test.path().join("app")).run(&["status"]);
    assert!(ran.exists());
}
