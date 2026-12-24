mod files;
mod git;

pub use crate::prompts::Prompts;
pub use crate::prompts::agent::{Abilities, AgentInfo};
pub use crate::prompts::origin::Origin;
pub use crate::prompts::skill::SkillInfo;
pub use files::document::{Alignment, Item, Line, Look, Piece, Span, Table};
pub use files::file::{
    DESIGNS, DesignInfo, FileContent, FileKind, FileView, NoFile, design_of, is_design,
};
pub use files::folder::{FolderAccess, FolderInfo, Repository, WorkspaceInfo};
pub use git::{GitChange, GitDone, GitFile, GitState, GitWork};
