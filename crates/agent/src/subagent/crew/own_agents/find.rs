use std::path::{Path, PathBuf};

use common::{Effort, Origin};

use crate::prompts::markdown::{FrontMatter, Shelf, first_bytes, gist, is_name};
use crate::subagent::crew::own_agents::OwnAgent;
use crate::tools::Allowed;

const FOLDERS: [&str; 2] = [".agents/agents", ".claude/agents"];
const DEEPEST: usize = 3;
const MOST: usize = 100;
const LONGEST_DESCRIPTION: usize = 1536;
const MODEL_OF_THE_CONVERSATION: &str = "inherit";
const PLAN: &str = "plan";
const ABOUT_THE_FOLDER: &str = "readme";

pub fn describes_an_agent(file: &Path) -> bool {
    let folder = file.parent().unwrap_or(file);
    let is_page = file.extension().is_some_and(|end| end == "md");
    is_page && FOLDERS.iter().any(|known| folder.ends_with(known))
}

pub fn on(shelf: Shelf<'_>) -> Vec<OwnAgent> {
    let paths = FOLDERS.map(|folder| shelf.pages(folder, DEEPEST, MOST));
    let pages = paths.iter().flatten().filter_map(|path| shelf.read(path));
    let agents = pages.filter_map(|page| agent(page, shelf.origin()));
    agents.take(MOST).collect()
}

fn agent((file, text): (PathBuf, String), origin: Origin) -> Option<OwnAgent> {
    let (head, body) = FrontMatter::split(&text);
    let name = head.text("name").or_else(|| name_of(&file))?;
    let about = head.text("description");
    let is_agent = about.is_some() || !name.eq_ignore_ascii_case(ABOUT_THE_FOLDER);
    let about = about.unwrap_or_else(|| gist(body));
    let name = name.split_whitespace().collect::<Vec<_>>().join("-");
    let model = head.text("model");
    let ready = is_agent && is_name(&name) && !about.is_empty();
    ready.then(|| OwnAgent {
        name,
        description: first_bytes(&about, LONGEST_DESCRIPTION).to_owned(),
        allowed: allowed(&head),
        model: model.filter(|model| model != MODEL_OF_THE_CONVERSATION),
        effort: head.text("effort").and_then(|name| Effort::named(&name)),
        origin,
        file,
        instructions: body.trim().to_owned(),
    })
}

fn name_of(file: &Path) -> Option<String> {
    file.file_stem()?.to_str().map(str::to_owned)
}

fn allowed(head: &FrontMatter) -> Allowed {
    let tools = |field: &str| Allowed::named(&head.list(field, |c| c == ','));
    let given = if head.has("tools") {
        tools("tools")
    } else {
        Allowed::everything()
    };
    let left = given.without(&tools("disallowedTools"));
    if head.text("permissionMode").as_deref() == Some(PLAN) {
        left.only_looking()
    } else {
        left
    }
}
