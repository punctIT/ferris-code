use std::collections::BTreeMap;
use std::sync::Arc;

use crate::mcp::tool::ServedTool;
use crate::prompts::markdown::catalog;

const MOST_FOUND: usize = 8;
const IN_THE_NAME: usize = 3;
const SHORTEST_WORD: usize = 3;

#[derive(Debug, Clone, Default, PartialEq)]
pub enum Offer {
    #[default]
    Nothing,
    Each(Vec<Arc<ServedTool>>),
    Search(Vec<Arc<ServedTool>>),
}

impl Offer {
    pub fn new(tools: Vec<Arc<ServedTool>>, most_bytes: usize) -> Self {
        let size: usize = tools.iter().map(|tool| tool.size).sum();
        if tools.is_empty() {
            Self::Nothing
        } else if size <= most_bytes {
            Self::Each(tools)
        } else {
            Self::Search(tools)
        }
    }

    pub fn tools(&self) -> &[Arc<ServedTool>] {
        match self {
            Self::Nothing => &[],
            Self::Each(tools) | Self::Search(tools) => tools,
        }
    }

    pub fn servers(&self) -> String {
        let mut servers: BTreeMap<&str, usize> = BTreeMap::new();
        for tool in self.tools() {
            *servers.entry(&tool.server).or_default() += 1;
        }
        let servers = servers.iter();
        let servers = servers.map(|(name, count)| match count {
            1 => format!("{name} (1 tool)"),
            count => format!("{name} ({count} tools)"),
        });
        servers.collect::<Vec<_>>().join(", ")
    }

    pub fn search(&self, asked: &str, most_bytes: usize) -> String {
        let asked = asked.to_lowercase();
        let words = asked.split(|c: char| !c.is_alphanumeric());
        let words: Vec<&str> = words
            .filter(|word| word.chars().count() >= SHORTEST_WORD)
            .collect();
        let mut found: Vec<(usize, &Arc<ServedTool>)> = self
            .tools()
            .iter()
            .map(|tool| (points(tool, &words), tool))
            .filter(|(points, _)| *points > 0)
            .collect();
        found.sort_by_key(|(points, _)| std::cmp::Reverse(*points));
        let mut text = String::new();
        for (_, tool) in found.into_iter().take(MOST_FOUND) {
            let one = format!(
                "{}: {}\nInput: {}\n\n",
                tool.full_name, tool.description, tool.schema
            );
            if !text.is_empty() && text.len() + one.len() > most_bytes {
                break;
            }
            text += &one;
        }
        if text.is_empty() {
            let all = self.tools().iter();
            let all = all.map(|tool| (tool.full_name.as_str(), tool.description.as_str()));
            let all = catalog(all, most_bytes).unwrap_or_default();
            return format!("Nothing matches these words. These are all the tools:\n{all}");
        }
        text.trim_end().to_owned()
    }
}

fn points(tool: &ServedTool, words: &[&str]) -> usize {
    let (name, about) = (tool.title().to_lowercase(), tool.description.to_lowercase());
    let points = words.iter().map(|word| {
        IN_THE_NAME * usize::from(name.contains(word)) + usize::from(about.contains(word))
    });
    points.sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn tools() -> Vec<Arc<ServedTool>> {
        let tool = |name: &str, about: &str| {
            json!({ "name": name, "description": about,
                "inputSchema": { "properties": { "id": { "type": "string" } } } })
        };
        let hub = [
            tool("create_issue", "Opens an issue in a repository"),
            tool("list_branches", "Lists the branches"),
        ];
        let mut tools = ServedTool::all("hub", &hub, false);
        tools.extend(ServedTool::all(
            "mail",
            &[tool("send", "Sends a letter")],
            false,
        ));
        tools
    }

    #[test]
    fn many_tools_are_offered_through_a_search() {
        assert_eq!(Offer::new(Vec::new(), 10), Offer::Nothing);
        assert!(matches!(Offer::new(tools(), 4000), Offer::Each(all) if all.len() == 3));
        let offer = Offer::new(tools(), 100);
        assert!(matches!(offer, Offer::Search(_)));
        assert_eq!(offer.servers(), "hub (2 tools), mail (1 tool)");
    }

    #[test]
    fn the_best_match_comes_first_with_its_input() {
        let offer = Offer::new(tools(), 0);
        let found = offer.search("open an issue, or list them", 4000);
        assert!(found.starts_with("mcp__hub__create_issue: Opens an issue"));
        assert!(found.contains("Input: {") && found.contains("mcp__hub__list_branches"));
        assert!(!found.contains("mail"));
        let short = offer.search("issue branches", 10);
        assert_eq!(short.matches("Input:").count(), 1);
        let nothing = offer.search("weather", 4000);
        assert!(nothing.contains("all the tools:\n- mcp__hub__create_issue: Opens"));
    }
}
