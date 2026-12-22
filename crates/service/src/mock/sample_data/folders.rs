use common::Repository;

pub fn repository(folder: &str) -> Option<Repository> {
    let branches: &[&str] = match folder.strip_prefix("~/projects/")? {
        "rust-code" => &["main", "gui-refactor", "provider-trait", "service"],
        "playground" => &["main", "gemini-stream", "tokio-channels"],
        _ => return None,
    };
    Some(Repository {
        root: folder.to_owned(),
        branch: Some("main".into()),
        branches: branches.iter().map(|b| (*b).to_owned()).collect(),
    })
}
