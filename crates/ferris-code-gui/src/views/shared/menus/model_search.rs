use common::ModelInfo;
use eframe::egui::{Id, Ui};

use crate::ui::widgets::{TextField, submitted};

const TOO_MANY_TO_READ: usize = 12;
const NAME: &str = "Find a model";
const HEIGHT: f32 = 36.0;

#[derive(Default)]
pub(in crate::views) struct ModelSearch {
    words: Vec<String>,
    pub just_opened: bool,
    pub entered: bool,
}

impl ModelSearch {
    pub(in crate::views) fn show(ui: &mut Ui, menu: &str, models: usize) -> Self {
        let id = Id::unique(("find-a-model", menu));
        let just_opened = just_opened(ui, id.with("opened"));
        if models <= TOO_MANY_TO_READ {
            return Self {
                just_opened,
                ..Self::default()
            };
        }
        let known = ui.data(|data| data.get_temp::<String>(id));
        let mut text = known.filter(|_| !just_opened).unwrap_or_default();
        let field = TextField::new(NAME)
            .hint(NAME)
            .id(id.with("field"))
            .height(HEIGHT)
            .show(ui, &mut text);
        if just_opened {
            field.request_focus();
        }
        ui.add_space(4.0);
        let words = words(&text);
        ui.data_mut(|data| data.insert_temp(id, text));
        Self {
            entered: submitted(ui, &field) && !words.is_empty(),
            words,
            just_opened,
        }
    }

    pub(in crate::views) fn finds(&self, model: &ModelInfo) -> bool {
        let known = format!("{} {}", model.name, model.id).to_lowercase();
        self.words.iter().all(|word| known.contains(word))
    }
}

fn words(text: &str) -> Vec<String> {
    let text = text.to_lowercase();
    text.split_whitespace().map(str::to_owned).collect()
}

fn just_opened(ui: &Ui, id: Id) -> bool {
    const FEW: u64 = 3;
    let now = ui.ctx().cumulative_pass_nr();
    ui.data_mut(|data| {
        let (since, last) = data.get_temp::<(u64, u64)>(id).unwrap_or_default();
        let since = if last + 1 < now { now } else { since };
        data.insert_temp(id, (since, now));
        now < since + FEW
    })
}

#[cfg(test)]
mod tests {
    use common::{ProviderKind, Sight, Thinking};

    use super::*;

    #[test]
    fn a_model_is_found_by_parts_of_its_name() {
        let model = ModelInfo {
            id: "openrouter/anthropic/claude-sonnet-5.6".into(),
            provider: ProviderKind::OpenRouter,
            name: "Anthropic: Claude Sonnet 5.6".into(),
            short: "Sonnet 5.6".into(),
            available: true,
            uses_tools: true,
            draws: false,
            note: None,
            thinking: Thinking::Never,
            efforts: Vec::new(),
            sight: Sight::Unknown,
        };
        let finds = |text: &str| {
            let search = ModelSearch {
                words: words(text),
                ..ModelSearch::default()
            };
            search.finds(&model)
        };
        assert!(finds("") && finds("SONNET") && finds(" 5.6  claude ") && finds("openrouter"));
        assert!(!finds("sonnet 5.5"));
    }
}
