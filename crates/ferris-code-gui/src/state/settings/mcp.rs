use common::{McpDraft, McpPlace, McpSecret, McpServer};

pub const KEY_HEADER: &str = "Authorization";

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum McpPage {
    #[default]
    List,
    Server(String),
    Form(McpForm),
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct McpForm {
    pub instead_of: Option<String>,
    pub name: String,
    pub by_link: bool,
    pub command: String,
    pub link: String,
    pub key: String,
    pub has_key: bool,
    pub show_values: bool,
    pub rows: Vec<McpRow>,
    pub focus: bool,
    pub waiting: bool,
    pub problem: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct McpRow {
    pub name: String,
    pub value: String,
    pub saved: bool,
}

impl McpForm {
    pub fn empty() -> Self {
        Self {
            focus: true,
            ..Self::default()
        }
    }

    pub fn of(server: &McpServer) -> Self {
        let text = server.place.text().to_owned();
        let by_link = !server.place.is_program();
        let (command, link) = if by_link {
            (String::new(), text)
        } else {
            (text, String::new())
        };
        let is_key = |name: &String| by_link && name == KEY_HEADER;
        let rows = server.secrets.iter().filter(|name| !is_key(name));
        Self {
            instead_of: Some(server.name.clone()),
            name: server.name.clone(),
            by_link,
            command,
            link,
            has_key: server.secrets.iter().any(is_key),
            rows: rows
                .map(|name| McpRow {
                    name: name.clone(),
                    value: String::new(),
                    saved: true,
                })
                .collect(),
            ..Self::default()
        }
    }

    pub fn is_pasted(&self) -> bool {
        !self.by_link && self.command.contains('{') && self.command.contains("\":")
    }

    pub fn is_ready(&self) -> bool {
        let place = if self.by_link {
            &self.link
        } else {
            &self.command
        };
        let named = !self.name.trim().is_empty() || self.is_pasted();
        named && !place.trim().is_empty() && !self.waiting
    }

    pub fn draft(&self) -> McpDraft {
        let given = |text: &str| Some(text.trim().to_owned()).filter(|text| !text.is_empty());
        let rows = self.rows.iter().filter(|row| !row.name.trim().is_empty());
        let secrets = rows.map(|row| McpSecret {
            name: row.name.trim().to_owned(),
            value: given(&row.value),
        });
        McpDraft {
            instead_of: self.instead_of.clone(),
            name: self.name.trim().to_owned(),
            place: if self.by_link {
                McpPlace::Address(self.link.trim().to_owned())
            } else {
                McpPlace::Program(self.command.trim().to_owned())
            },
            key: given(&self.key).filter(|_| self.by_link),
            secrets: secrets.collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::{McpStatus, Origin};

    fn server(place: McpPlace, secrets: &[&str]) -> McpServer {
        McpServer {
            name: "notes".into(),
            origin: Origin::Personal,
            place,
            secrets: secrets.iter().map(ToString::to_string).collect(),
            status: McpStatus::Ready,
            signed_in: false,
            tools: Vec::new(),
        }
    }

    #[test]
    fn a_change_starts_from_what_is_saved() {
        let link = McpPlace::Address("https://a.b".into());
        let mut form = McpForm::of(&server(link.clone(), &[KEY_HEADER, "X-Team"]));
        assert!(form.by_link && form.has_key && form.is_ready());
        assert_eq!(form.rows.len(), 1);
        form.rows.push(McpRow::default());
        let draft = form.draft();
        assert_eq!(draft.instead_of.as_deref(), Some("notes"));
        assert_eq!((draft.place, draft.key), (link, None));
        let kept = McpSecret {
            name: "X-Team".into(),
            value: None,
        };
        assert_eq!(draft.secrets, [kept]);
        let program = McpPlace::Program("node a.js".into());
        let form = McpForm::of(&server(program, &[KEY_HEADER]));
        assert!(!form.has_key && form.rows.len() == 1);
    }

    #[test]
    fn a_name_is_needed_only_for_a_command_or_a_link() {
        let mut form = McpForm::empty();
        assert!(!form.is_ready());
        form.command = "npx server".into();
        assert!(!form.is_ready());
        form.name = "notes".into();
        assert!(form.is_ready());
        form.by_link = true;
        assert!(!form.is_ready());
        form.by_link = false;
        form.name.clear();
        form.command = r#"{ "mcpServers": { "a": { "command": "x" } } }"#.into();
        assert!(form.is_ready());
        form.waiting = true;
        assert!(!form.is_ready());
    }
}
