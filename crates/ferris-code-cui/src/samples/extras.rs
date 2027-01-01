use common::{
    Abilities, AgentInfo, Correspondent, DayUsage, Letter, Limit, LimitOf, McpPlace, McpServer,
    McpStatus, McpTool, ModelLimits, Origin, Prompts, ProviderKind, ProviderUsage, ServerEvent,
    SessionId, SkillInfo, Spent, SubagentKind, TeamChange, TeamTask, TeamTaskState,
};

use crate::samples::conversation::MAIN;
use crate::samples::world::A_FOLDER;

pub fn extras() -> Vec<ServerEvent> {
    let session = SessionId(MAIN);
    let folder = Some(A_FOLDER.to_owned());
    let mut events = vec![
        ServerEvent::UsageRead(vec![usage()]),
        ServerEvent::PromptsRead {
            folder: folder.clone(),
            prompts: prompts(),
        },
        ServerEvent::McpServers {
            folder,
            servers: servers(),
        },
        ServerEvent::TeamTasksChanged {
            session,
            change: TeamChange {
                is_new: true,
                tasks: tasks(),
            },
        },
    ];
    let letters = letters().into_iter();
    events.extend(letters.map(|letter| ServerEvent::LetterWritten { session, letter }));
    events
}

fn usage() -> ProviderUsage {
    let day = |day: &str, thousands: u64| DayUsage {
        day: day.into(),
        spent: Spent {
            requests: thousands as u32,
            sent: thousands * 900,
            reused: thousands * 400,
            answered: thousands * 100,
        },
    };
    let limit = |of, most, left| Limit {
        of,
        most,
        left,
        full_in: 30,
    };
    ProviderUsage {
        provider: ProviderKind::Groq,
        days: vec![
            day("2026-12-24", 12),
            day("2026-12-25", 0),
            day("2026-12-26", 48),
            day("2026-12-27", 90),
            day("2026-12-28", 30),
            day("2026-12-29", 64),
            day("2026-12-30", 21),
        ],
        limits: vec![ModelLimits {
            model: "Big Thinker 120B".into(),
            limits: vec![
                limit(LimitOf::RequestsPerDay, 1000, 640),
                limit(LimitOf::TokensPerMinute, 8000, 700),
            ],
        }],
    }
}

fn prompts() -> Prompts {
    let agent = |kind, about: &str, origin| AgentInfo {
        kind,
        description: about.into(),
        can: Abilities {
            look: true,
            change_files: false,
            run_commands: false,
            use_servers: false,
        },
        model: None,
        origin,
        file: None,
    };
    Prompts {
        skills: vec![SkillInfo {
            name: "release".into(),
            description: "Writes the notes for a new version".into(),
            hint: Some("[version]".into()),
            origin: Origin::Project,
            file: None,
        }],
        agents: vec![
            agent(
                SubagentKind::Explore,
                "Looks through the project and reports",
                Origin::BuiltIn,
            ),
            agent(
                SubagentKind::Own("reviewer".into()),
                "Reads a change and says what can go wrong",
                Origin::Personal,
            ),
        ],
    }
}

fn servers() -> Vec<McpServer> {
    let server = |name: &str, place, status, tools: &[&str]| McpServer {
        name: name.into(),
        origin: Origin::Project,
        place,
        secrets: Vec::new(),
        status,
        signed_in: false,
        tools: tools
            .iter()
            .map(|name| McpTool {
                name: (*name).into(),
                description: String::new(),
                only_reads: true,
            })
            .collect(),
    };
    let failed = McpStatus::Failed {
        why: "It stopped before it was ready".into(),
        words: Vec::new(),
    };
    vec![
        server(
            "tickets",
            McpPlace::Address("https://example.com/mcp".into()),
            McpStatus::Ready,
            &["find", "read"],
        ),
        server(
            "database",
            McpPlace::Program("npx database-server".into()),
            McpStatus::NeedsYes,
            &[],
        ),
        server("maps", McpPlace::Program("maps".into()), failed, &[]),
    ]
}

fn tasks() -> Vec<TeamTask> {
    let task = |number, text: &str, state, who: Option<&str>| TeamTask {
        number,
        text: text.into(),
        state,
        after: Vec::new(),
        only: None,
        who: who.map(str::to_owned),
        result: None,
    };
    vec![
        task(
            1,
            "Look for old prices",
            TeamTaskState::Done,
            Some("Agent 1"),
        ),
        task(2, "Test the basket", TeamTaskState::Taken, Some("Agent 2")),
        task(3, "Write the notes", TeamTaskState::Free, None),
    ]
}

fn letters() -> Vec<Letter> {
    let letter = |from, to, text: &str| Letter {
        from,
        to,
        text: text.into(),
    };
    let one = || Correspondent::Agent("Agent 1".into());
    vec![
        letter(
            one(),
            Correspondent::Agent("Agent 2".into()),
            "The old price is still used in `invoice.rs`. Can you test it too?",
        ),
        letter(Correspondent::Main, one(), "Good find, thank you."),
    ]
}
