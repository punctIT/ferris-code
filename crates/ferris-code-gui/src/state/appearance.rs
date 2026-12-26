use std::sync::Arc;

use crate::themes::{Library, Look};
use crate::ui::theme::fonts::installed::Installed;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LookPart {
    Theme,
    Background,
    Mascot,
}

#[derive(Default)]
pub struct Appearance {
    pub library: Library,
    pub look: Arc<Look>,
    pub fonts: Installed,
    pub sought_font: String,
    pub making: bool,
    problem: Option<(LookPart, String)>,
}

impl Appearance {
    pub fn tell(&mut self, part: LookPart, problem: Option<String>) {
        self.problem = problem.map(|problem| (part, problem));
    }

    pub fn problem_with(&self, part: LookPart) -> Option<&str> {
        let (of, problem) = self.problem.as_ref()?;
        (*of == part).then_some(problem)
    }
}
