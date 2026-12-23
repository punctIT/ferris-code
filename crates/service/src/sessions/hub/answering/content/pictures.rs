use std::fs;
use std::path::PathBuf;

use agent::provider::ChatMessage;
use common::{Block, HowToAnswer, Picture, SessionId, WaitingMessage};

use crate::server::ClientId;
use crate::sessions::hub::{Hub, News};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asked {
    pub text: String,
    pub pictures: Vec<Picture>,
}

impl From<WaitingMessage> for Asked {
    fn from(message: WaitingMessage) -> Self {
        Self {
            text: message.text,
            pictures: message.pictures,
        }
    }
}

impl Asked {
    pub fn new(text: &str) -> Self {
        Self {
            text: text.trim().to_owned(),
            pictures: Vec::new(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.text.is_empty() && self.pictures.is_empty()
    }

    pub fn blocks(&self) -> Vec<Block> {
        let text = Some(self.text.clone()).filter(|text| !text.is_empty());
        let pictures = self.pictures.iter().cloned().map(Block::Picture);
        pictures.chain(text.map(Block::Text)).collect()
    }

    pub fn message(&self) -> ChatMessage {
        ChatMessage::user(&self.text).with_pictures(self.pictures.clone())
    }
}

impl Hub {
    pub(in crate::sessions::hub) fn keep_pictures(
        &mut self,
        app: ClientId,
        id: SessionId,
        text: String,
        paths: Vec<String>,
        how: HowToAnswer,
    ) {
        let album = self.archive.album_of(id);
        let pasted = self.archive.pasted();
        let tell = self.tell.clone();
        self.runtime.spawn_blocking(move || {
            let mut asked = Asked::new(&text);
            for path in paths.iter().map(PathBuf::from) {
                match album.keep_file(&path) {
                    Ok(picture) => asked.pictures.push(picture),
                    Err(problem) => {
                        let _ = tell.send(News::NotAPicture(app, id, problem));
                    }
                }
                if pasted.is_some() && path.parent() == pasted.as_deref() {
                    let _ = fs::remove_file(&path);
                }
            }
            let _ = tell.send(News::PicturesKept(app, id, asked, how));
        });
    }
}
