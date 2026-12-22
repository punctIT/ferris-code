use sha2::{Digest, Sha256};

pub const PREFIX: &str = "mcp__";
const LONGEST: usize = 64;
const MARK: usize = 8;

pub fn full(server: &str, tool: &str) -> String {
    let name = joined(server, tool);
    if name.len() > LONGEST {
        marked(server, tool)
    } else {
        name
    }
}

pub fn marked(server: &str, tool: &str) -> String {
    let sum = Sha256::digest(format!("{server}\n{tool}").as_bytes());
    let mark: String = sum.iter().map(|byte| format!("{byte:02x}")).collect();
    let name = joined(server, tool);
    let start = &name[..name.len().min(LONGEST - MARK - 1)];
    format!("{start}_{}", &mark[..MARK])
}

fn joined(server: &str, tool: &str) -> String {
    format!("{PREFIX}{}__{}", clean(server), clean(tool))
}

pub fn clean(name: &str) -> String {
    let allowed = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '-';
    let name = name.trim().chars();
    name.map(|c| if allowed(c) { c } else { '_' }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_name_is_one_that_models_accept() {
        assert_eq!(full("github", "get_issue"), "mcp__github__get_issue");
        assert_eq!(full("My notes", "ia notita!"), "mcp__My_notes__ia_notita_");
        let long = "a_tool_with_a_very_long_name_that_says_everything_it_does";
        let (one, two) = (full("server", long), full("server", &format!("{long}_too")));
        assert_eq!((one.len(), two.len()), (LONGEST, LONGEST));
        assert_ne!(one, two);
    }
}
