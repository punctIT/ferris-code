mod arguments;
mod command;
mod find;

use std::fs;
use std::path::{Path, PathBuf};

use common::{Origin, SkillInfo};

use command::Command;

use crate::permission::{Grants, Reach};
use crate::project::workspace::{Boundary, plain};
use crate::prompts::markdown::{Shelf, catalog, shorten};

const STUDIO: &str = include_str!("studio.md");

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skill {
    pub name: String,
    pub description: String,
    pub hint: Option<String>,
    pub origin: Origin,
    pub file: Option<PathBuf>,
    has_folder: bool,
    for_user: bool,
    for_model: bool,
    arguments: Vec<String>,
    body: String,
}

impl Skill {
    pub fn start(&self, given: &str, most_bytes: usize, grants: &Grants) -> String {
        if let Some(Ok(folder)) = self.folder().map(fs::canonicalize) {
            grants.add(&folder, Reach::Read);
        }
        self.text(given, most_bytes)
    }

    fn text(&self, given: &str, most_bytes: usize) -> String {
        let folder = self.folder().map(plain);
        let folder = folder.map(|folder| folder.display().to_string());
        let folder = folder.as_deref();
        let text = arguments::fill(&self.body, given, &self.arguments, folder);
        let mut text = shorten(text.trim(), most_bytes);
        if let Some(folder) = folder {
            text += &format!("\n\n[The other files of this skill are in {folder}]");
        }
        text
    }

    fn folder(&self) -> Option<&Path> {
        self.file.as_deref()?.parent().filter(|_| self.has_folder)
    }

    fn is_called(&self, name: &str) -> bool {
        self.name.to_lowercase() == name.to_lowercase()
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Skills(Vec<Skill>);

impl Skills {
    pub fn find(project: Option<&Boundary>, home: Option<&Path>) -> Self {
        let mut skills: Vec<Skill> = Vec::new();
        let shelves = [home.map(Shelf::Personal), project.map(Shelf::Project)];
        let own = project.and_then(|_| find::built_in(STUDIO));
        let found = shelves.into_iter().flatten().flat_map(find::on);
        for skill in found.chain(own) {
            if !skills.iter().any(|known| known.is_called(&skill.name)) {
                skills.push(skill);
            }
        }
        skills.sort_by_key(|skill| skill.name.to_lowercase());
        Self(skills)
    }

    pub fn for_user(&self) -> Vec<SkillInfo> {
        let shown = self.0.iter().filter(|skill| skill.for_user);
        let info = |skill: &Skill| SkillInfo {
            name: skill.name.clone(),
            description: skill.description.clone(),
            hint: skill.hint.clone(),
            origin: skill.origin,
            file: (skill.file.as_deref()).map(|file| plain(file).display().to_string()),
        };
        shown.map(info).collect()
    }

    fn called_by_user(&self, name: &str) -> Option<&Skill> {
        let mut shown = self.0.iter().filter(|skill| skill.for_user);
        shown.find(|skill| skill.is_called(name))
    }

    pub fn called_by_model(&self, name: &str) -> Option<&Skill> {
        let name = name.trim().trim_start_matches('/');
        self.of_model().find(|skill| skill.is_called(name))
    }

    pub fn started_by(&self, message: &str, most_bytes: usize, grants: &Grants) -> Option<String> {
        let command = Command::read(message)?;
        let skill = self.called_by_user(command.name)?;
        let text = skill.start(command.given, most_bytes, grants);
        Some(format!(
            "{}\n\n[With this the user started the skill {}. Its instructions:]\n\n{text}",
            message.trim(),
            skill.name
        ))
    }

    pub fn any_for_model(&self) -> bool {
        self.of_model().next().is_some()
    }

    fn of_model(&self) -> impl Iterator<Item = &Skill> + Clone {
        self.0.iter().filter(|skill| skill.for_model)
    }

    pub fn catalog(&self, most_bytes: usize) -> Option<String> {
        let skills = self.of_model();
        let skills = skills.map(|skill| (skill.name.as_str(), skill.description.as_str()));
        catalog(skills, most_bytes)
    }
}

#[cfg(test)]
mod tests;
