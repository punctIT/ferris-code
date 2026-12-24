const NOTE: &str = "[The user speaks of agents. If they want agents at work, start them now, also for a small test: with share_tasks for a list of tasks or for many agents, which take the next task by themselves, else with spawn_agent. Those that have to talk to each other do it with tell_agent: say in each task whom to write to and what. A file or a script is no agent, so write none for this.]";
const PLAN_NOTE: &str = "[The user speaks of agents, and plan mode is on: nobody starts to work yet. Look around yourself, then show your plan with propose_plan and say in it which agent does what. The agents start after the user says yes.]";
const WITH_AT: &str = "[With @ the user asks for ";
const ONLY_LOOKS_NOW: &str = "Plan mode is on, so it can only look now: send it only for what your plan needs to know. Its work starts after the user says yes to the plan.";

const NEAR: usize = 4;
const STARTS: [&str; 30] = [
    "start", "spawn", "launch", "send", "run", "use", "make", "creat", "porn", "ponr", "ponor",
    "lans", "trimi", "rul", "folos", "fa", "cre", "lanc", "lanz", "envi", "envo", "inici", "usa",
    "want", "need", "vreau", "vrea", "doresc", "quiero", "util",
];
const SEVERAL: [&str; 27] = [
    "two", "three", "four", "five", "several", "more", "many", "doi", "doua", "trei", "patru",
    "cinci", "multi", "mai", "deux", "trois", "zwei", "drei", "dos", "tres", "due", "tre",
    "parallel", "paralel", "some", "niste", "cativa",
];

pub(in crate::subagent) fn with_at(who: &str, how: &str, only_plans: bool) -> String {
    if only_plans {
        return format!("{WITH_AT}{who}. {ONLY_LOOKS_NOW}]");
    }
    format!(
        "{WITH_AT}{who}. {how} Write the task from this message, with what it needs to know from the conversation. Then tell the user what matters from the report.]"
    )
}

pub(in crate::subagent) fn note_for(message: &str, only_plans: bool) -> Option<String> {
    let note = if only_plans { PLAN_NOTE } else { NOTE };
    wants_agents(message).then(|| note.to_owned())
}

pub(crate) fn asks_for_agents(message: &str) -> bool {
    let notes = [NOTE, PLAN_NOTE, WITH_AT];
    notes.iter().any(|note| message.contains(note))
}

fn wants_agents(message: &str) -> bool {
    let words = message.split(|c: char| !c.is_alphanumeric());
    let words: Vec<String> = words.filter(|w| !w.is_empty()).map(plain).collect();
    let mut places = words.iter().enumerate();
    places.any(|(place, word)| {
        let before = &words[place.saturating_sub(NEAR)..place];
        is_below(word)
            || is_agent(word)
                && before.iter().any(|before| {
                    before == "sub"
                        || before.chars().all(|c| c.is_ascii_digit())
                        || SEVERAL.contains(&before.as_str())
                        || (before != "user"
                            && STARTS.iter().any(|start| before.starts_with(start)))
                })
    })
}

fn plain(word: &str) -> String {
    let letters = word.chars().flat_map(char::to_lowercase);
    let letters = letters.map(|letter| match letter {
        'ț' | 'ţ' => 't',
        'ș' | 'ş' => 's',
        'î' => 'i',
        'ă' | 'â' | 'á' => 'a',
        'é' | 'è' => 'e',
        _ => letter,
    });
    letters.collect()
}

fn is_below(word: &str) -> bool {
    let rest = word.strip_prefix("sub");
    rest.is_some_and(|rest| is_agent(rest) || rest.starts_with("acet"))
}

fn is_agent(word: &str) -> bool {
    let is_other = ["agentic", "agentie", "agentia", "agentur"]
        .iter()
        .any(|other| word.starts_with(other));
    let Some(rest) = word.strip_prefix("ag").filter(|_| !is_other) else {
        return false;
    };
    let near: Vec<char> = rest.chars().take(3).collect();
    near.contains(&'t') && (near.contains(&'e') || near.contains(&'n'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn agents_are_asked_for_in_many_ways() {
        for message in [
            "hai sa incercam , ponreste 2 subagetni care sa comunice intre ei",
            "poti pornii 2 agenti care comunica?",
            "Pornește doi agenți deodată",
            "ii zic sas ponreasca un subagent",
            "Start two agents: one writes, one checks",
            "use sub-agents for this",
            "Let several agents look",
            "Lance trois agents",
            "vreau niște agenți care să vorbească",
            "I want agents that talk",
        ] {
            assert!(wants_agents(message), "{message}");
            for only_plans in [false, true] {
                let note = note_for(message, only_plans).unwrap();
                assert!(asks_for_agents(&format!("{message}\n\n{note}")));
                assert_eq!(note.contains("start them now"), !only_plans);
            }
        }
        for only_plans in [false, true] {
            let note = with_at("the agent tester", "Send it.", only_plans);
            assert!(asks_for_agents(&note));
            assert_eq!(note.contains("Send it."), !only_plans);
        }
    }

    #[test]
    fn other_agents_are_left_alone() {
        for message in [
            "Fix the user agent header",
            "What does src/agent.py do?",
            "Add a button to the agenda",
            "Repară agentul din pagina de contact",
            "Write about a travel agency",
            "Submit the form again",
            "",
        ] {
            assert_eq!(note_for(message, false), None, "{message}");
        }
        assert!(!asks_for_agents("start two agents"));
    }
}
