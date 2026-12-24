use crate::permission::Permissions;
use crate::prompts::skills::Skills;
use crate::subagent::Crew;
use crate::tools::most_bytes;

pub fn whole(
    typed: &str,
    skills: &Skills,
    crew: Option<&Crew>,
    most_tokens: u32,
    permissions: &Permissions,
) -> Option<String> {
    let skill = skills.started_by(typed, most_bytes(most_tokens), &permissions.grants);
    let only_plans = permissions.only_plans();
    match crew.and_then(|crew| crew.asked_for(typed, only_plans)) {
        Some(agents) => {
            let text = skill.as_deref().unwrap_or(typed);
            Some(format!("{text}\n\n{agents}"))
        }
        None => skill,
    }
}

pub fn at_the_start(typed: &str, inside: &str, today: &str) -> String {
    format!("{typed}\n\n[Today is {today}. The project folder holds: {inside}.]")
}
