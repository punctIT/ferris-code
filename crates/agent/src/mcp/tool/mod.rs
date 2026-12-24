mod answer;
mod mirrored_headers;
mod name;
mod offered_tools;
mod schema;

use std::collections::HashSet;
use std::sync::Arc;

use serde_json::Value;

use crate::mcp::tool::mirrored_headers::Mirrored;
use crate::prompts::markdown::shorten;
use crate::provider::ToolSpec;
pub use answer::Answer;
pub use name::PREFIX;
pub use offered_tools::Offer;

const LONGEST_DESCRIPTION: usize = 2000;
const LONGEST_INPUT: usize = 200;

#[derive(Debug, Clone, PartialEq)]
pub struct ServedTool {
    pub server: String,
    pub name: String,
    pub full_name: String,
    pub description: String,
    pub only_reads: bool,
    schema: Value,
    size: usize,
    mirrored: Vec<Mirrored>,
}

impl ServedTool {
    fn read(server: &str, written: &Value, mirrors_input: bool) -> Option<Self> {
        let text = |field: &str| written[field].as_str().map(str::trim).unwrap_or_default();
        let name = Some(text("name")).filter(|name| !name.is_empty())?;
        let schema = &written["inputSchema"];
        let mirrored = if mirrors_input {
            mirrored_headers::find(schema)?
        } else {
            Vec::new()
        };
        let title = [text("description"), text("title"), name].into_iter();
        let description = title.into_iter().find(|text| !text.is_empty())?;
        let schema = schema::clean(schema);
        let description = shorten(description, LONGEST_DESCRIPTION);
        Some(Self {
            server: server.to_owned(),
            name: name.to_owned(),
            full_name: name::full(server, name),
            size: name.len() + description.len() + schema.to_string().len(),
            description,
            only_reads: written["annotations"]["readOnlyHint"] == true,
            schema,
            mirrored,
        })
    }

    pub fn all(server: &str, written: &[Value], mirrors_input: bool) -> Vec<Arc<Self>> {
        let mut taken = HashSet::new();
        let read = written.iter();
        let tools = read.filter_map(|tool| Self::read(server, tool, mirrors_input));
        let tools = tools.map(|mut tool| {
            if !taken.insert(tool.full_name.clone()) {
                tool.full_name = name::marked(server, &tool.name);
            }
            Arc::new(tool)
        });
        tools.collect()
    }

    pub fn title(&self) -> String {
        format!("{}: {}", self.server, self.name)
    }

    pub fn mirrored(&self, input: &Value) -> impl Iterator<Item = (String, String)> {
        self.mirrored.iter().filter_map(|field| field.of(input))
    }

    pub fn spec(&self) -> ToolSpec {
        ToolSpec {
            name: self.full_name.clone().into(),
            description: self.description.clone().into(),
            parameters: self.schema.clone(),
        }
    }
}

pub fn shown_input(input: &Value) -> Vec<String> {
    let fields = input.as_object().into_iter().flatten();
    let lines = fields.flat_map(|(name, value)| {
        let value = match value {
            Value::String(text) => text.clone(),
            other => other.to_string(),
        };
        let lines = format!("{name}: {value}");
        lines.lines().map(str::to_owned).collect::<Vec<_>>()
    });
    lines.take(LONGEST_INPUT).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_tool_is_read_with_what_the_model_needs() {
        let written = [
            json!({ "name": "get.issue", "title": "Get an issue",
                "inputSchema": { "type": "object", "properties": { "n": { "type": "integer" } } },
                "annotations": { "readOnlyHint": true } }),
            json!({ "name": "get_issue", "description": " Gets it. ", "inputSchema": {} }),
            json!({ "description": "No name" }),
        ];
        let tools = ServedTool::all("my hub", &written, false);
        assert_eq!(tools.len(), 2);
        let (first, second) = (&tools[0], &tools[1]);
        assert_eq!(first.full_name, "mcp__my_hub__get_issue");
        assert_eq!(first.title(), "my hub: get.issue");
        assert_eq!(first.description, "Get an issue");
        assert!(first.only_reads && !second.only_reads);
        assert_ne!(first.full_name, second.full_name);
        assert!(second.full_name.starts_with("mcp__my_hub__get_issue_"));
        assert_eq!(second.spec().parameters["type"], "object");
    }

    #[test]
    fn what_goes_out_is_shown_line_by_line() {
        let input = json!({ "body": "One\nTwo", "labels": ["bug"], "title": "Hi" });
        let shown = shown_input(&input);
        assert_eq!(
            shown,
            ["body: One", "Two", "labels: [\"bug\"]", "title: Hi"]
        );
        assert!(shown_input(&json!({})).is_empty());
    }
}
