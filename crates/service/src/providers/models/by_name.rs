use common::{ModelInfo, ProviderKind};

use crate::providers::Providers;
use crate::providers::models::bounds::Bounds;

const CLAUDE: &str = "claude";
const FAMILIES: [&str; 4] = ["fable", "opus", "sonnet", "haiku"];

impl Providers {
    pub fn named(&self, written: &str, bounds: &Bounds) -> Option<String> {
        let written = bare(written);
        let models = self.models();
        let known = || {
            models
                .iter()
                .filter(|model| model.available && !model.draws)
                .filter(|model| self.is_within(&model.id, bounds))
        };
        let called = |model: &&ModelInfo| {
            let id = model.id.to_lowercase();
            let names = [&model.name, &model.short].map(|name| name.to_lowercase());
            id == written || id.ends_with(&format!("/{written}")) || names.contains(&written)
        };
        let of_family = |model: &&ModelInfo| {
            model.provider == ProviderKind::Anthropic && model.id.contains(&written)
        };
        let family = || known().find(of_family).filter(|_| is_family(&written));
        let model = known().find(called).or_else(family)?;
        Some(model.id.clone())
    }
}

pub fn can_be_another(written: &str) -> bool {
    let written = bare(written);
    is_family(&written) || written.starts_with(CLAUDE)
}

fn is_family(written: &str) -> bool {
    FAMILIES.contains(&written)
}

fn bare(written: &str) -> String {
    let name = written.split('[').next().unwrap_or_default();
    name.trim().to_lowercase()
}
