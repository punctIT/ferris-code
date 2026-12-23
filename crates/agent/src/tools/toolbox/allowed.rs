use common::Abilities;

use crate::mcp::PREFIX;
use crate::tools::commands::{check_command, run_command};
use crate::tools::files::changing::{edit_file, write_file};
use crate::tools::files::looking::{list_files, read_file, search};
use crate::tools::web::{read_web_page, search_web};

const LOOKING: [&str; 5] = [
    list_files::NAME,
    search::NAME,
    read_file::NAME,
    read_web_page::NAME,
    search_web::NAME,
];
const WORKING: [&str; 4] = [
    edit_file::NAME,
    write_file::NAME,
    run_command::NAME,
    check_command::NAME,
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Allowed {
    ours: Vec<&'static str>,
    served: Vec<String>,
    not_served: Vec<String>,
}

impl Allowed {
    fn ours(tools: Vec<&'static str>) -> Self {
        Self {
            ours: tools,
            served: Vec::new(),
            not_served: Vec::new(),
        }
    }

    pub fn looking() -> Self {
        Self::ours(LOOKING.into())
    }

    pub fn everything() -> Self {
        Self {
            served: vec![PREFIX.into()],
            ..Self::ours([&LOOKING[..], &WORKING[..]].concat())
        }
    }

    pub fn named(names: &[String]) -> Self {
        let names = names.iter();
        let names = names.map(|name| name.split('(').next().unwrap_or_default().trim());
        let mut named = Self::ours(Vec::new());
        for name in names {
            if name == "*" || name.eq_ignore_ascii_case("all") {
                return Self::everything();
            } else if name.starts_with(PREFIX) {
                named.served.push(name.to_owned());
            } else {
                named.ours.extend(meant_by(name));
            }
        }
        let mut all = Self::everything().ours;
        all.retain(|tool| named.ours.contains(tool));
        Self { ours: all, ..named }
    }

    pub fn without(mut self, other: &Self) -> Self {
        self.ours.retain(|tool| !other.has(tool));
        self.served.retain(|name| !other.served.contains(name));
        self.not_served.extend_from_slice(&other.served);
        self
    }

    pub fn only_looking(mut self) -> Self {
        self.ours.retain(|tool| LOOKING.contains(tool));
        Self::ours(self.ours)
    }

    pub fn has(&self, tool: &str) -> bool {
        let named = |names: &[String]| names.iter().any(|name| covers(name, tool));
        self.ours.contains(&tool) || (named(&self.served) && !named(&self.not_served))
    }

    pub fn uses_servers(&self) -> bool {
        !self.served.is_empty()
    }

    pub fn is_empty(&self) -> bool {
        self.ours.is_empty() && self.served.is_empty()
    }

    pub fn only_looks(&self) -> bool {
        !self.uses_servers() && !self.ours.iter().any(|tool| WORKING.contains(tool))
    }

    pub fn abilities(&self) -> Abilities {
        Abilities {
            look: self.ours.iter().any(|tool| LOOKING.contains(tool)),
            change_files: self.has(edit_file::NAME) || self.has(write_file::NAME),
            run_commands: self.has(run_command::NAME),
            use_servers: self.uses_servers(),
        }
    }
}

fn covers(name: &str, tool: &str) -> bool {
    let start = name.trim_end_matches('*');
    if start.len() < name.len() || start == PREFIX {
        return tool.starts_with(start);
    }
    let rest = tool.strip_prefix(name);
    rest.is_some_and(|rest| rest.is_empty() || rest.starts_with("__"))
}

fn meant_by(name: &str) -> Vec<&'static str> {
    match name.to_lowercase().as_str() {
        "read" | "notebookread" | read_file::NAME => vec![read_file::NAME],
        "grep" | search::NAME => vec![search::NAME],
        "glob" | "ls" | list_files::NAME => vec![list_files::NAME],
        "webfetch" | "fetch" | read_web_page::NAME => vec![read_web_page::NAME],
        "websearch" | search_web::NAME => vec![search_web::NAME],
        "edit" | "multiedit" | edit_file::NAME => vec![edit_file::NAME],
        "write" | write_file::NAME => vec![write_file::NAME],
        "bash" | "powershell" | run_command::NAME => {
            vec![run_command::NAME, check_command::NAME]
        }
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(names: &[&str]) -> Allowed {
        let names: Vec<String> = names.iter().map(ToString::to_string).collect();
        Allowed::named(&names)
    }

    #[test]
    fn tools_are_known_by_our_names_and_by_the_usual_ones() {
        assert_eq!(
            named(&[
                "Read",
                "grep",
                "Glob",
                "WebFetch(domain:x.org)",
                "WebSearch"
            ]),
            Allowed::looking()
        );
        assert_eq!(
            named(&[
                "search",
                "list_files",
                "read_file",
                "read_web_page",
                "search_web"
            ]),
            Allowed::looking()
        );
        assert_eq!(named(&["Read", "*"]), Allowed::everything());
        let commands = named(&["Bash(git diff:*"]);
        assert!(commands.has("run_command") && commands.has("check_command"));
        assert!(!commands.has("read_file") && !commands.only_looks());
        assert!(named(&["DrawPicture", ""]).is_empty());
    }

    #[test]
    fn what_is_taken_away_stays_away() {
        let quiet = Allowed::everything().without(&named(&["Bash", "Write"]));
        let can = Abilities {
            look: true,
            change_files: true,
            run_commands: false,
            use_servers: true,
        };
        assert_eq!(quiet.abilities(), can);
        assert_eq!(quiet.only_looking(), Allowed::looking());
        assert!(named(&["Bash"]).only_looking().is_empty());
    }

    #[test]
    fn tools_of_servers_go_by_server_or_by_name() {
        let hub = named(&["Read", "mcp__hub"]);
        assert!(hub.has("mcp__hub__send") && hub.uses_servers() && !hub.only_looks());
        assert!(!hub.has("mcp__hubs__send") && !hub.has("mcp__mail__send"));
        let one = named(&["mcp__hub__get_*", "mcp__mail__send"]);
        assert!(one.has("mcp__hub__get_issue") && one.has("mcp__mail__send"));
        assert!(!one.has("mcp__hub__send") && !one.has("mcp__mail__send_all"));
        let everything = Allowed::everything();
        assert!(everything.has("mcp__any__thing") && !Allowed::looking().uses_servers());
        let less = everything.without(&hub);
        assert!(less.has("mcp__mail__send") && !less.has("mcp__hub__send"));
        assert!(!hub.without(&named(&["mcp__hub"])).uses_servers());
    }
}
