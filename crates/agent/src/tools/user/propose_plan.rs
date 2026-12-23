use serde::Deserialize;
use serde_json::json;

use crate::provider::ToolSpec;

pub const NAME: &str = "propose_plan";

const LONGEST: usize = 20_000;

#[derive(Deserialize)]
pub struct Input {
    plan: String,
}

pub fn spec() -> ToolSpec {
    ToolSpec {
        name: NAME.into(),
        description: "Show the user your finished plan and wait for a yes. Look around first, so that the plan names real files. If the answer is yes, you can change files and run commands.".into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "plan": {
                    "type": "string",
                    "description": "Markdown: a title, what changes and in which files, in order, and how you will check it",
                },
            },
            "required": ["plan"],
        }),
    }
}

pub fn read(input: &Input) -> Result<String, String> {
    let plan = input.plan.trim();
    if plan.is_empty() {
        return Err("The plan is empty.".into());
    }
    if plan.len() > LONGEST {
        return Err("The plan is too long. Keep what matters and propose it again.".into());
    }
    Ok(plan.to_owned())
}

pub fn title(plan: &str) -> &str {
    let mut lines = plan.lines().map(str::trim);
    let heading = lines.find_map(|line| {
        let words = line.trim_start_matches('#');
        (words.len() < line.len()).then(|| words.trim())
    });
    heading.filter(|title| !title.is_empty()).unwrap_or("Plan")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plan_is_named_after_its_first_heading() {
        assert_eq!(
            title("Some words\n\n## Fix the parser\n# Later"),
            "Fix the parser"
        );
        assert_eq!(title("1. Do it"), "Plan");
        assert_eq!(title("#\ntext"), "Plan");
    }

    #[test]
    fn an_empty_plan_is_sent_back() {
        let plan = |plan: &str| read(&Input { plan: plan.into() });
        assert_eq!(plan("\n# Fix\n"), Ok("# Fix".to_owned()));
        assert!(plan(" \n").is_err());
        assert!(plan(&"x".repeat(LONGEST + 1)).is_err());
    }
}
