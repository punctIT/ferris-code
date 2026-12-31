use common::client::suggestions::command;
use common::{PermissionMode, Prompts, SessionKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fits {
    Always,
    InSession,
    InCode,
    InChat,
    InCodeSession,
    OnNewCode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Scope {
    pub kind: SessionKind,
    pub in_session: bool,
    pub in_folder: bool,
    pub mode: PermissionMode,
}

macro_rules! commands {
    ($($name:ident $typed:literal $fits:ident $about:literal)*) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum Command {
            $($name,)*
        }

        impl Command {
            pub const ALL: &'static [Self] = &[$(Self::$name,)*];

            pub fn name(self) -> &'static str {
                match self { $(Self::$name => $typed,)* }
            }

            pub fn description(self) -> &'static str {
                match self { $(Self::$name => $about,)* }
            }

            fn fits(self) -> Fits {
                match self { $(Self::$name => Fits::$fits,)* }
            }
        }
    };
}

commands! {
    New "new" InSession "Start a new session"
    Sessions "sessions" Always "Find a session and open it"
    Chat "chat" InCode "Go to your chats, without files"
    Code "code" InChat "Go to your code sessions"
    Folder "folder" OnNewCode "Choose the folder to work in"
    Model "model" Always "Choose the model"
    Effort "effort" Always "Choose how hard the model works"
    Thinking "thinking" Always "Let the model think first, or not"
    Mode "mode" InCode "Choose what the agent asks you about"
    Rename "rename" InSession "Rename this session"
    Pin "pin" InSession "Pin this session to the top, or unpin it"
    Btw "btw" InSession "Ask on the side, without adding it to the conversation"
    Team "team" InCodeSession "See what your agents write to each other"
    Copy "copy" InSession "Copy the whole conversation"
    Compact "compact" InSession "Summarize the conversation to make room for more"
    Changes "changes" InCodeSession "See which files were changed"
    Delete "delete" InSession "Delete this session"
    Agents "agents" Always "See your agents"
    Skills "skills" Always "See your skills"
    Mcp "mcp" Always "See your MCP servers and turn them on or off"
    Providers "providers" Always "Add a key and connect models"
    Usage "usage" Always "See what you used and what is left"
    Theme "theme" Always "Change between dark and light"
    Motion "motion" Always "Let Ferris move, or sit still"
    Help "help" Always "See the keys and the commands"
    Quit "quit" Always "Close the app"
}

impl Command {
    pub fn hint(self) -> Option<&'static str> {
        (self == Self::Btw).then_some("your question")
    }

    pub fn offered(prompts: &Prompts, scope: Scope) -> impl Iterator<Item = Self> {
        let in_code = scope.kind == SessionKind::Code;
        let fits = move |command: &Self| match command.fits() {
            Fits::Always => true,
            Fits::InSession => scope.in_session,
            Fits::InCode => in_code,
            Fits::InChat => !in_code,
            Fits::InCodeSession => in_code && scope.in_session,
            Fits::OnNewCode => in_code && !scope.in_session,
        };
        let is_free = |command: &Self| {
            let mut skills = prompts.skills.iter();
            !skills.any(|skill| skill.name == command.name())
        };
        let all = Self::ALL.iter().copied();
        all.filter(move |command| fits(command) && is_free(command))
    }

    pub fn typed(text: &str, prompts: &Prompts, scope: Scope) -> Option<Self> {
        let name = command(text.trim_end())?;
        Self::offered(prompts, scope).find(|command| command.name() == name)
    }

    pub fn words_aside<'a>(text: &'a str, prompts: &Prompts, scope: Scope) -> Option<&'a str> {
        let (name, words) = text.strip_prefix('/')?.split_once(char::is_whitespace)?;
        let mut offered = Self::offered(prompts, scope);
        offered.find(|command| command.name() == name && *command == Self::Btw)?;
        Some(words.trim()).filter(|words| !words.is_empty())
    }
}
