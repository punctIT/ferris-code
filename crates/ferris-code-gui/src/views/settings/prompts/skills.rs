use common::SkillInfo;
use eframe::egui::Ui;

use crate::views::ViewContext;
use crate::views::settings::controls::section;
use crate::views::settings::prompts::{Row, example, groups, place, row, words};

const EXAMPLE: &str = "\
---
description: Reviews my changes before a commit
---
Read the files I changed.
Look for bugs, unclear names and missing tests.
Start with the most important problem.";

pub fn show(ui: &mut Ui, cx: &mut ViewContext<'_>) {
    words(
        ui,
        "Skills are instructions you write once and use again. Type / in a message to start one. The model can also open one by itself when it fits what you asked for.",
    );
    let store = cx.store;
    let skills = &store.prompts(cx.state.folder(store)).skills;
    groups(ui, cx, skills, |skill| skill.origin, skill);
    section(ui, "add your own");
    ui.add_space(6.0);
    words(
        ui,
        "Make a folder with the name of the skill and put a file named SKILL.md in it:",
    );
    ui.add_space(6.0);
    example(ui, EXAMPLE);
    place(ui, ".agents/skills/review/SKILL.md", "for one project");
    place(ui, "~/.agents/skills/review/SKILL.md", "for every project");
    ui.add_space(8.0);
    words(
        ui,
        "Skills and commands you already have in .claude/skills and .claude/commands work too. Rules for the whole project belong in AGENTS.md or CLAUDE.md, which are read at every message.",
    );
}

fn skill(ui: &mut Ui, cx: &mut ViewContext<'_>, skill: &SkillInfo) {
    let shown = Row {
        name: &format!("/{}", skill.name),
        note: skill.hint.as_deref(),
        description: &skill.description,
        file: skill.file.as_deref(),
    };
    row(ui, cx, &shown, 0.0, |_, _| {});
}
