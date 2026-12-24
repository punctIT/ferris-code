use agent::provider::Usage;
use common::{Limit, LimitOf, ProviderKind, ProviderUsage, ServerEvent, SessionId, Spent, SpentOn};

use crate::sessions::hub::Hub;
use crate::sessions::hub::publishing::To;
use crate::sessions::session::archive::Record;

impl Hub {
    pub(in crate::sessions::hub) fn learn_limits(&mut self, id: SessionId, limits: Vec<Limit>) {
        let run = self.session(id).and_then(|s| s.run.as_ref());
        let Some((kind, model)) = run.map(|run| (run.provider, run.model.clone())) else {
            return;
        };
        let mut known = limits.iter();
        let a_minute = known.find(|limit| limit.of == LimitOf::TokensPerMinute);
        if let Some(most) = a_minute.and_then(|limit| u32::try_from(limit.most).ok()) {
            self.providers.learn_limit(kind, &model, most);
        }
        self.usage.learn(self.providers.slug(kind), &model, limits);
    }

    pub(in crate::sessions::hub) fn spent(&mut self, id: SessionId, usage: Usage) {
        let run = self.session(id).and_then(|s| s.run.as_ref());
        let Some(provider) = run.map(|run| run.provider) else {
            return;
        };
        let spent = Spent {
            requests: 1,
            sent: usage.sent.into(),
            reused: usage.reused.into(),
            answered: usage.answered.into(),
        };
        for id in [Some(id), self.parent_of(id)].into_iter().flatten() {
            self.spent_in(id, provider, spent);
        }
        let slug = self.providers.slug(provider);
        if !slug.is_empty() {
            self.usage.add(slug, spent);
        }
        self.publish_usage(To::Everyone);
    }

    fn spent_in(&mut self, id: SessionId, provider: ProviderKind, spent: Spent) {
        let Some(session) = self.session_mut(id) else {
            return;
        };
        let all = &mut session.talk.get_or_insert_default().spent;
        add(all, provider, spent);
        let all = all.clone();
        self.save(id, &Record::Spent(all));
        self.publish_details(id);
    }

    pub(in crate::sessions::hub) fn publish_usage(&self, to: To) {
        self.emit(to, &ServerEvent::UsageRead(self.usage_of_all()));
    }

    fn usage_of_all(&self) -> Vec<ProviderUsage> {
        let models = self.providers.models();
        let providers = self.providers.infos().into_iter().map(|info| {
            let slug = self.providers.slug(info.kind);
            let ready = info.enabled && (info.key_hint.is_some() || !info.needs_key);
            let mut limits = self.usage.limits(slug);
            limits.retain(|_| ready);
            for limits in &mut limits {
                let id = format!("{slug}/{}", limits.model);
                if let Some(model) = models.iter().find(|model| model.id == id) {
                    limits.model.clone_from(&model.name);
                }
            }
            ProviderUsage {
                provider: info.kind,
                days: self.usage.days(slug),
                limits,
            }
        });
        providers.collect()
    }
}

fn add(all: &mut Vec<SpentOn>, provider: ProviderKind, spent: Spent) {
    match all.iter_mut().find(|known| known.provider == provider) {
        Some(known) => known.spent += spent,
        None => all.push(SpentOn { provider, spent }),
    }
}
