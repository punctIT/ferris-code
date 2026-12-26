const TO_SAVE: f64 = 0.4;
const TO_ANSWER: f64 = 5.0;

#[derive(Default)]
pub struct Saving {
    due: Option<f64>,
    sent: Option<(String, f64)>,
}

impl Saving {
    pub fn changed(&mut self, now: f64) {
        self.due = Some(now + TO_SAVE);
    }

    pub fn answered(&mut self) -> Option<String> {
        self.sent.take().map(|(text, _)| text)
    }

    pub fn give_up(&mut self) {
        self.due = None;
    }

    pub fn is_done(&self) -> bool {
        self.due.is_none() && self.sent.is_none()
    }

    pub fn wait(&self, now: f64) -> Option<f64> {
        let due = match &self.sent {
            Some((_, since)) => Some(since + TO_ANSWER),
            None => self.due,
        };
        due.map(|due| (due - now).max(0.0))
    }

    pub fn send(&mut self, now: f64, text: &str) -> String {
        let text = self.answered().unwrap_or_else(|| {
            self.due = None;
            text.to_owned()
        });
        self.sent = Some((text.clone(), now));
        text
    }
}
