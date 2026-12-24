use common::{AgentInfo, Origin};
use eframe::egui::Ui;

use crate::views::ViewContext;
use crate::views::settings::controls::section;
use crate::views::settings::prompts::{Row, example, groups, place, row, words};
use crate::views::settings::providers::models::agent_model;
use crate::views::shared::agents::abilities;

const SAME: &str = "Same as the conversation";
const SELECT: f32 = 216.0;
const EXAMPLE: &str = "\
---
description: Reviews a change and reports what is wrong
tools: Read, Grep, Glob
---
Read the files that changed and the code that uses them.
Look for bugs first, then for missing tests.
Report each problem with the file and the line.";

pub fn show(ui: &mut Ui, cx: &mut ViewContext<'_>) {
    words(
        ui,
        "An agent does one part of the work in a conversation of its own, then reports back. The main agent sends one when it helps. To ask for one yourself, type @ in a message and pick it.",
    );
    let store = cx.store;
    let agents = &store.prompts(cx.state.folder(store)).agents;
    groups(ui, cx, agents, |agent| agent.origin, agent);
    ui.add_space(8.0);
    words(
        ui,
        "An agent that only looks can do well with a quick, cheap model. What an agent reads is sent to the provider of its model.",
    );
    section(ui, "add your own");
    ui.add_space(6.0);
    words(
        ui,
        "Make a file with the name of the agent. Write what it is for at the top, then how it should work:",
    );
    ui.add_space(6.0);
    example(ui, EXAMPLE);
    place(ui, ".agents/agents/reviewer.md", "for one project");
    place(ui, "~/.agents/agents/reviewer.md", "for every project");
    ui.add_space(8.0);
    words(
        ui,
        "The line with tools keeps an agent to those tools; without it, the agent can also change files and run commands, and you are asked as usual. A line such as model: opus gives it a model of its own. Agents you already have in .claude/agents work too. A file without the part at the top is an agent too: its first sentence says what it is for.",
    );
}

fn agent(ui: &mut Ui, cx: &mut ViewContext<'_>, agent: &AgentInfo) {
    let name = match agent.origin {
        Origin::BuiltIn => agent.kind.label(),
        Origin::Project | Origin::Personal => agent.kind.name(),
    };
    let shown = Row {
        name,
        note: Some(abilities(agent.can)),
        description: &agent.description,
        file: agent.file.as_deref(),
    };
    row(ui, cx, &shown, SELECT, |ui, cx| {
        let usual = agent.model.as_ref();
        let usual = usual.map_or(SAME.to_owned(), |model| format!("From its file: {model}"));
        agent_model(ui, cx, &agent.kind, &usual, SELECT - 10.0);
    });
}
