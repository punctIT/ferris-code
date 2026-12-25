use common::{AllowedModels, ProviderKind};

use crate::providers::Providers;

pub struct Bounds {
    pub allowed: AllowedModels,
    pub provider: ProviderKind,
    pub model: String,
}

impl Bounds {
    pub fn are_closed(&self) -> bool {
        self.allowed != AllowedModels::AnyModel
    }

    pub fn has(&self, provider: ProviderKind, model: &str) -> bool {
        match self.allowed {
            AllowedModels::SameModel => provider == self.provider && model == self.model,
            AllowedModels::SameProvider => provider == self.provider,
            AllowedModels::AnyModel => true,
        }
    }
}

impl Providers {
    pub fn is_within(&self, id: &str, bounds: &Bounds) -> bool {
        let known = self.list.iter().find_map(|p| {
            let model = id.strip_prefix(&*p.known.slug)?.strip_prefix('/')?;
            Some((p.known.kind, model))
        });
        known.map_or(!bounds.are_closed(), |(provider, model)| {
            bounds.has(provider, model)
        })
    }
}
