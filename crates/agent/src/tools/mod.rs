mod action;
mod agents;
mod commands;
mod extensions;
mod files;
#[cfg(test)]
mod tests;
mod toolbox;
mod user;
pub mod web;

pub(crate) use action::report::clip;
pub use action::report::{Refusal, Report, most_bytes};
pub use action::scene::{Scene, Wanted};
pub use action::{
    Action, Look, aim_of, can_look_again, changed_file, checks, gives_a_page, may_repeat,
    read_again, steps_in, tasks_in, touches,
};
pub use agents::share_tasks::{NAME as SHARE_TASKS, ShareTasks};
pub use agents::spawn_agent::{Errand, NAME as SPAWN_AGENT, OtherModels, SpawnAgent};
pub use agents::tell_agent::{NAME as TELL_AGENT, TellAgent};
pub use commands::check_command::CheckCommand;
pub use commands::run_command::{NAME as RUN_COMMAND, RunCommand, in_one_line};
pub use extensions::use_skill::UseSkill;
pub use files::changing::change::Change;
pub use files::changing::write_file::NAME as WRITE_FILE;
pub use files::looking::list_files::at_a_glance;
pub use files::looking::read_file::NAME as READ_FILE;
pub use toolbox::Toolbox;
pub use toolbox::allowed::Allowed;
pub use toolbox::kit::Kit;
pub use toolbox::role::Role;
pub use user::ask_user::NAME as ASK_USER;
pub(crate) use user::make_picture::{MakePicture, NAME as MAKE_PICTURE, spec as make_picture_spec};
pub use user::propose_plan::{NAME as PROPOSE_PLAN, title as plan_title};
pub use web::read_web_page::ReadWebPage;
pub use web::search_web::{MOST_FOUND, SearchWeb};
pub use web::see_page::SeePage;
pub use web::show_page::ShowPage;
