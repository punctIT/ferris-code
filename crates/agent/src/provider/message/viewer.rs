use crate::pictures::{Album, Seen};
use crate::provider::{ChatMessage, Question};

const CANT_SEE: &str = "It was not sent, because this model can't see pictures.";
const EARLIER: &str = "It was sent earlier and isn't sent again.";
const GONE: &str = "It is no longer there.";

pub(in crate::provider) struct Viewer<'a> {
    album: Option<&'a Album>,
    earlier: usize,
}

pub(in crate::provider) struct Shown {
    pub text: String,
    pub pictures: Vec<Seen>,
}

impl<'a> Viewer<'a> {
    pub(in crate::provider) fn new(question: &Question<'a>, most: usize) -> Self {
        let pictures = question.messages.iter().map(|m| m.pictures().len());
        Self {
            album: question.album,
            earlier: pictures.sum::<usize>().saturating_sub(most),
        }
    }

    pub(in crate::provider) fn show(&mut self, message: &ChatMessage) -> Shown {
        let mut shown = Shown {
            text: message.content().to_owned(),
            pictures: Vec::new(),
        };
        for picture in message.pictures() {
            let missing = match self.album {
                None => Some(CANT_SEE),
                Some(_) if self.earlier > 0 => {
                    self.earlier -= 1;
                    Some(EARLIER)
                }
                Some(album) => match album.open(picture) {
                    Some(seen) => {
                        shown.pictures.push(seen);
                        None
                    }
                    None => Some(GONE),
                },
            };
            if !shown.text.is_empty() {
                shown.text.push('\n');
            }
            let name = &picture.name;
            shown.text += &match missing {
                Some(why) => format!("[Picture: {name}. {why}]"),
                None => format!("[Picture: {name}]"),
            };
        }
        shown
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::{TestFolder, picture};

    #[test]
    fn only_the_newest_pictures_are_sent_and_only_to_who_can_see() {
        let folder = TestFolder::new("viewer");
        let album = Album::new(Some(folder.path().to_owned()), 1);
        let keep = |name: &str, width| album.keep(name, &picture(width, 9)).unwrap();
        let lost = common::Picture {
            file: "1/lost.png".into(),
            ..keep("lost.png", 7)
        };
        let ask = |content: &str, pictures| ChatMessage::User {
            content: content.into(),
            pictures,
        };
        let talk = [
            ask("Old", vec![keep("a.png", 8)]),
            ask("", vec![keep("b.png", 9), lost]),
        ];
        let look = |album, most| {
            let question = Question {
                album,
                ..Question::plain("model", &talk)
            };
            let mut viewer = Viewer::new(&question, most);
            talk.each_ref().map(|message| {
                let shown = viewer.show(message);
                (shown.text, shown.pictures.len())
            })
        };
        let second = format!("[Picture: b.png]\n[Picture: lost.png. {GONE}]");
        let expected = [
            (format!("Old\n[Picture: a.png. {EARLIER}]"), 0),
            (second.clone(), 1),
        ];
        assert_eq!(look(Some(&album), 2), expected);
        let expected = [("Old\n[Picture: a.png]".into(), 1), (second, 1)];
        assert_eq!(look(Some(&album), 9), expected);
        let [(old, seen), _] = look(None, 9);
        assert_eq!(
            (old, seen),
            (format!("Old\n[Picture: a.png. {CANT_SEE}]"), 0)
        );
    }
}
