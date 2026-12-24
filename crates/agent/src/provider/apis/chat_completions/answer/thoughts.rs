use common::{Effort, Thinking};

const OPEN: &str = "<think>";
const CLOSE: &str = "</think>";

const WITH_LEVELS: &str = "gpt-oss";
const ALWAYS: [&str; 5] = ["deepseek-r1", "qwq", "magistral", "minimax-m2", "thinking"];
const NEVER: [&str; 2] = ["coder", "instruct"];
const OPTIONAL: [&str; 8] = [
    "qwen3", "gemma-4", "gemma4", "glm-4.5", "glm-4.6", "glm-4.7", "glm-5", "smollm3",
];

pub(in crate::provider) fn of_local(id: &str) -> Thinking {
    let id = id.to_lowercase().replace('_', ".");
    let one_of = |list: &[&str]| list.iter().any(|part| id.contains(part));
    if id.contains(WITH_LEVELS) || one_of(&ALWAYS) {
        Thinking::Always
    } else if one_of(&OPTIONAL) && !one_of(&NEVER) {
        Thinking::Optional
    } else {
        Thinking::Never
    }
}

pub(in crate::provider) fn efforts_of_local(id: &str) -> Vec<Effort> {
    if id.to_lowercase().contains(WITH_LEVELS) {
        Effort::between(Effort::Low, Effort::High)
    } else {
        Vec::new()
    }
}

#[derive(Default)]
enum Place {
    #[default]
    Start,
    Inside,
    JustAfter,
    Answer,
}

#[derive(Default)]
pub(in crate::provider::apis::chat_completions) struct Filter {
    place: Place,
    waiting: String,
    thoughts: String,
}

impl Filter {
    pub fn answer_in(&mut self, text: &str) -> String {
        if matches!(self.place, Place::Answer) {
            return text.to_owned();
        }
        self.waiting += text;
        if matches!(self.place, Place::Start) {
            let start = self.waiting.trim_start();
            if let Some(thought) = start.strip_prefix(OPEN) {
                self.waiting = thought.to_owned();
                self.place = Place::Inside;
            } else if OPEN.starts_with(start) {
                return String::new();
            } else {
                self.place = Place::Answer;
                return std::mem::take(&mut self.waiting);
            }
        }
        if matches!(self.place, Place::Inside) {
            let Some(end) = self.waiting.find(CLOSE) else {
                let tail = self.waiting.len().saturating_sub(CLOSE.len());
                let tail = self.waiting.floor_char_boundary(tail);
                self.thoughts.extend(self.waiting.drain(..tail));
                return String::new();
            };
            self.thoughts += &self.waiting[..end];
            self.waiting.drain(..end + CLOSE.len());
            self.place = Place::JustAfter;
        }
        let answer = self.waiting.trim_start().to_owned();
        self.waiting.clear();
        if !answer.is_empty() {
            self.place = Place::Answer;
        }
        answer
    }

    pub fn heard(&mut self) -> String {
        std::mem::take(&mut self.thoughts)
    }

    pub fn left_over(&mut self) -> String {
        match self.place {
            Place::Start => std::mem::take(&mut self.waiting),
            _ => String::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn heard(pieces: &[&str]) -> String {
        let mut filter = Filter::default();
        let mut answer: String = pieces.iter().map(|p| filter.answer_in(p)).collect();
        answer += &filter.left_over();
        answer
    }

    #[test]
    fn thoughts_written_into_the_answer_are_left_out() {
        let whole = "\n<think>\nLet me see… 2 < 3\n</think>\n\nIt is 4. <think>";
        assert_eq!(heard(&[whole]), "It is 4. <think>");
        let letters: Vec<String> = whole.chars().map(String::from).collect();
        let letters: Vec<&str> = letters.iter().map(String::as_str).collect();
        assert_eq!(heard(&letters), "It is 4. <think>");
        assert_eq!(heard(&["<think>never", " done"]), "");
        for pieces in [vec![whole], letters] {
            let mut filter = Filter::default();
            pieces.iter().for_each(|p| drop(filter.answer_in(p)));
            assert_eq!(filter.heard(), "\nLet me see… 2 < 3\n");
        }
    }

    #[test]
    fn an_answer_without_thoughts_stays_as_it_is() {
        for answer in ["", " ", "<", "<thin", "<div>", " Hello"] {
            assert_eq!(heard(&[answer]), answer);
        }
        assert_eq!(heard(&["<th", "ead>"]), "<thead>");
    }

    #[test]
    fn local_models_are_known_by_their_names() {
        for (id, thinking) in [
            ("Qwen3_5-9B-Q4_K_M", Thinking::Optional),
            ("qwen3:8b", Thinking::Optional),
            ("unsloth/gemma-4-12b-it-GGUF", Thinking::Optional),
            ("GLM-4_7-Flash", Thinking::Optional),
            ("qwen3-coder-30b", Thinking::Never),
            ("qwen3-4b-thinking-2507", Thinking::Always),
            ("gpt-oss-20b", Thinking::Always),
            ("llama3.2:3b", Thinking::Never),
        ] {
            assert_eq!(of_local(id), thinking, "{id}");
        }
        assert_eq!(efforts_of_local("GPT-OSS:20b").len(), 3);
        assert!(efforts_of_local("qwen3:8b").is_empty());
    }
}
