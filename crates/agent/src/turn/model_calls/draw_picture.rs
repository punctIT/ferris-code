use std::path::Path;

use common::{Picture, ToolKind, ToolOutput, ToolStatus};
use serde_json::json;

use crate::pictures::Album;
use crate::provider::{Call, ChatMessage, Endpoint, Failure, Provider, Wish};
use crate::tools::{MAKE_PICTURE, MakePicture, Report, clip, in_one_line};
use crate::turn::model_calls::retry::{Pace, Patience};
use crate::turn::step::Done;
use crate::turn::step::tool_card::Card;
use crate::turn::{Host, Outcome, Progress, Task};

const MOST_SENT: usize = 4;
const LONGEST_NAME: usize = 60;
const LONGEST_TARGET: usize = 200;
const HERE_IT_IS: &str = "Here is the picture.";
const NO_WORDS: &str = "Write what the picture should show.";
const NONE_YET: &str = "There is no picture in this conversation yet. Make a new one.";
const MADE: &str = "The user sees the picture now and can save it with a click on it. It is not a file of the project.";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Painter {
    pub endpoint: Endpoint,
    pub name: String,
}

pub(in crate::turn) struct Easel<'a, H> {
    pub provider: &'a Provider,
    pub painter: &'a Painter,
    pub album: &'a Album,
    pub host: &'a H,
}

struct Made {
    pictures: Vec<Picture>,
    words: String,
}

pub async fn draw<H: Host>(
    provider: &Provider,
    task: &Task,
    pace: Pace,
    host: &H,
) -> Result<Outcome, Failure> {
    let painter = Painter {
        endpoint: task.model.endpoint.clone(),
        name: task.model.name.clone(),
    };
    let easel = Easel {
        provider,
        painter: &painter,
        album: &task.album,
        host,
    };
    let is_user = |message: &&ChatMessage| matches!(message, ChatMessage::User { .. });
    let asked = task.history.iter().rfind(is_user);
    let words = asked.map_or("", ChatMessage::content).trim();
    if words.is_empty() {
        return Err(Failure::Refused(NO_WORDS.into()));
    }
    let shown = asked.map_or(&[][..], ChatMessage::pictures);
    let shown = if shown.is_empty() {
        last_picture(&task.history)
    } else {
        shown
    };
    let mut patience = Patience::new(pace);
    let made = easel.draw(words, shown, &mut patience).await?;
    let said = Some(made.words.trim()).filter(|said| !said.is_empty());
    if let Some(said) = said {
        host.report(Progress::Text(said.to_owned()));
    }
    for picture in &made.pictures {
        host.report(Progress::Picture(picture.clone()));
    }
    for message in remembered(words, &made.pictures, said.unwrap_or(HERE_IT_IS)) {
        host.report(Progress::Said(message));
    }
    Ok(Outcome {
        said: said.unwrap_or_default().to_owned(),
        ..Outcome::default()
    })
}

impl<H: Host> Easel<'_, H> {
    pub async fn take(&self, call: &Call, talk: &[ChatMessage], patience: &mut Patience) -> Done {
        let wish = match MakePicture::read(call) {
            Ok(wish) => wish,
            Err(why) => return Done::unclear(why),
        };
        let before = if wish.change_last {
            last_picture(talk)
        } else {
            &[]
        };
        if wish.change_last && before.is_empty() {
            return Done::badly(NONE_YET);
        }
        let target = clip(&in_one_line(&wish.prompt), LONGEST_TARGET);
        let mut card = Card::new(ToolKind::Draw, target, self.host);
        card.show(ToolStatus::Running);
        match self.draw(&wish.prompt, before, patience).await {
            Ok(made) => {
                let mut report = Report::failed(MADE);
                report.failed = false;
                report.output = ToolOutput::None;
                if let Some(first) = made.pictures.first() {
                    report = Report::picture(first.clone());
                    report.content = MADE.into();
                }
                report.pictures = made.pictures;
                card.finish(report)
            }
            Err(failure) => card.finish(Report::failed(why(&failure))),
        }
    }

    async fn draw(
        &self,
        words: &str,
        pictures: &[Picture],
        patience: &mut Patience,
    ) -> Result<Made, Failure> {
        let pictures = pictures.iter().rev().take(MOST_SENT).rev();
        let seen: Vec<_> = pictures.filter_map(|p| self.album.open(p)).collect();
        let wish = Wish {
            model: &self.painter.name,
            words,
            pictures: &seen,
        };
        let drawing = patience
            .draw(self.provider, &self.painter.endpoint, wish, self.host)
            .await?;
        if let Some(usage) = drawing.usage {
            self.host.report(Progress::Used(usage));
        }
        let name = clip(&in_one_line(words), LONGEST_NAME);
        let kept = drawing.pictures.iter();
        let kept = kept.map(|bytes| self.album.keep_whole(&name, bytes));
        Ok(Made {
            pictures: kept.collect::<Result<_, _>>().map_err(Failure::Refused)?,
            words: drawing.words,
        })
    }
}

fn last_picture(talk: &[ChatMessage]) -> &[Picture] {
    let mut shown = talk.iter().rev().map(ChatMessage::pictures);
    let last = shown.find(|pictures| !pictures.is_empty());
    last.map_or(&[], |pictures| &pictures[pictures.len() - 1..])
}

fn remembered(words: &str, pictures: &[Picture], said: &str) -> [ChatMessage; 3] {
    let file = pictures.first().map(|picture| Path::new(&picture.file));
    let mark = file.and_then(Path::file_stem).unwrap_or_default();
    let id = format!("made_{}", mark.to_string_lossy());
    let call = Call {
        id: id.clone(),
        name: MAKE_PICTURE.into(),
        arguments: json!({ "prompt": words }).to_string(),
    };
    [
        ChatMessage::Assistant {
            content: String::new(),
            calls: vec![call],
            original: None,
        },
        ChatMessage::Tool {
            call: id,
            content: MADE.into(),
            failed: false,
            pictures: pictures.to_vec(),
        },
        ChatMessage::assistant(said),
    ]
}

fn why(failure: &Failure) -> String {
    let why = match failure {
        Failure::Refused(why) => why,
        Failure::Declined => "The provider declined it.",
        Failure::KeyRejected => "The API key can't be used for this.",
        Failure::LimitReached { .. } => "The limit of the provider is used up.",
        Failure::TooLarge { .. } => "The words or the picture are too long.",
        _ => "The provider can't be reached.",
    };
    format!("No picture was made. {why}")
}
