use ::common::Workspace;
use appcui::prelude::*;

use crate::text::width::width_of;
use crate::text::wrapping::lines;

const WIDTH: usize = 62;

pub struct Question {
    title: &'static str,
    text: String,
    yes: &'static str,
    no: &'static str,
    is_risky: bool,
}

impl Question {
    pub fn trust(workspace: &Workspace) -> Self {
        let text = format!(
            "{}\n\nThe agent can read the files in it by itself. It asks you before it changes a file or runs a command.\n\nTrust it only if you know where its files come from.",
            workspace.folder
        );
        Self {
            title: "Do you trust this folder?",
            text,
            yes: "&Trust folder",
            no: "&No",
            is_risky: false,
        }
    }

    pub fn full_auto() -> Self {
        Self {
            title: "Let the agent do everything?",
            text: "The agent works to the end without asking you anything. A wrong command can delete files, so use it where you can get your work back.".into(),
            yes: "&Turn it on",
            no: "&Cancel",
            is_risky: true,
        }
    }

    pub fn delete(title: &str, is_aside: bool) -> Self {
        let (question, text) = if is_aside {
            (
                "Delete this side chat?",
                format!("“{title}” will be gone for good. The main chat stays as it is."),
            )
        } else {
            (
                "Delete this session?",
                format!(
                    "“{title}” and its whole conversation will be gone for good. The files in your project stay as they are."
                ),
            )
        };
        Self {
            title: question,
            text,
            yes: "&Delete",
            no: "&Cancel",
            is_risky: true,
        }
    }

    pub fn undo(files: u32) -> Self {
        let what = match files {
            1 => "The file goes".to_owned(),
            files => format!("{files} files go"),
        };
        Self {
            title: "Undo these changes?",
            text: format!(
                "{what} back to how they were before this message. What commands did stays as it is."
            )
            .replace("The file goes back to how they were", "The file goes back to how it was"),
            yes: "&Undo",
            no: "&Cancel",
            is_risky: false,
        }
    }

    pub fn leave() -> Self {
        Self {
            title: "Close the app?",
            text: "An agent is still at work. If you close the app now, it stops.".into(),
            yes: "&Close",
            no: "&Stay",
            is_risky: true,
        }
    }
}

pub fn ask(question: Question) -> Option<bool> {
    Asking::new(&question).show()
}

#[ModalWindow(events = ButtonEvents + WindowEvents, response = bool)]
struct Asking {
    yes: Handle<Button>,
}

impl Asking {
    fn new(question: &Question) -> Self {
        let inside = WIDTH - 4;
        let rows = lines(&question.text, inside);
        let height = rows.len() as u32 + 6;
        let background = if question.is_risky {
            window::Background::Warning
        } else {
            window::Background::Normal
        };
        let place = Layout::aligned(Alignment::Center, WIDTH as u32, height);
        let mut asking = Self {
            base: ModalWindow::with_type(
                question.title,
                place,
                window::Flags::None,
                window::Type::Rounded,
                background,
            ),
            yes: Handle::None,
        };
        for (y, row) in rows.into_iter().enumerate() {
            let text = question.text[row].trim_end();
            let place = Layout::absolute(1, y as i32 + 1, inside as u32, 1);
            asking.add(Label::new(&text.replace('&', "&&"), place));
        }
        let wide = |text: &str| width_of(text) as u32 + 5;
        let bottom = |right: u32, text: &str| {
            LayoutBuilder::new()
                .right_anchor(right as i32)
                .bottom_anchor(0)
                .width(wide(text))
                .height(1)
                .build()
        };
        let flat = button::Type::Flat;
        let no = Button::with_type(question.no, bottom(1, question.no), flat);
        let place = bottom(wide(question.no) + 2, question.yes);
        let yes = Button::with_type(question.yes, place, flat);
        if question.is_risky {
            asking.yes = asking.add(yes);
            asking.add(no);
        } else {
            asking.add(no);
            asking.yes = asking.add(yes);
        }
        asking
    }
}

impl ButtonEvents for Asking {
    fn on_pressed(&mut self, handle: Handle<Button>) -> EventProcessStatus {
        self.exit_with(handle == self.yes);
        EventProcessStatus::Processed
    }
}

impl WindowEvents for Asking {}
