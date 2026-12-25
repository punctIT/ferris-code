use crate::providers::Providers;
use crate::providers::models::bounds::Bounds;
use crate::providers::provider::Provider;

#[derive(Debug, PartialEq, Eq)]
pub enum Asked {
    One(String),
    Several(Vec<String>),
    Nothing,
}

struct Candidate<'a> {
    id: String,
    name: &'a str,
    favourite: Option<usize>,
    words: Vec<String>,
}

impl Candidate<'_> {
    fn is_called(&self, written: &str) -> bool {
        let id = self.id.to_lowercase();
        id == written || id.ends_with(&format!("/{written}")) || self.name.to_lowercase() == written
    }

    fn has_all(&self, words: &[String]) -> bool {
        words
            .iter()
            .all(|word| self.words.iter().any(|own| fits(own, word)))
    }

    fn other_numbers(&self, words: &[String]) -> usize {
        let own = self.words.iter();
        own.filter(|own| is_number(own) && !words.contains(own))
            .count()
    }
}

impl Providers {
    pub fn asked_for(&self, written: &str, bounds: &Bounds) -> Asked {
        let written = written.trim().to_lowercase();
        let words = words(&written);
        if words.is_empty() {
            return Asked::Nothing;
        }
        if let Some(provider) = self.list.iter().find(|p| is_called(p, &written)) {
            let best = candidates(provider, bounds).into_iter().next();
            return best.map_or(Asked::Nothing, |best| Asked::One(best.id));
        }
        let known = self.list.iter().flat_map(|p| candidates(p, bounds));
        let mut known: Vec<_> = known.collect();
        if let Some(place) = known.iter().position(|model| model.is_called(&written)) {
            return Asked::One(known.swap_remove(place).id);
        }
        known.retain(|model| model.has_all(&words));
        if words.iter().any(|word| is_number(word)) {
            let fewest = known.iter().map(|model| model.other_numbers(&words)).min();
            known.retain(|model| Some(model.other_numbers(&words)) == fewest);
        }
        let clear = known.len() == 1;
        let best = known
            .iter()
            .position(|model| clear || model.favourite.is_some());
        match best {
            Some(place) => Asked::One(known.swap_remove(place).id),
            None if known.is_empty() => Asked::Nothing,
            None => Asked::Several(known.into_iter().map(|model| model.id).collect()),
        }
    }

    pub fn for_agents(&self, room: usize, bounds: &Bounds) -> Option<String> {
        let known = self
            .list
            .iter()
            .map(|p| (&p.known.label, candidates(p, bounds)));
        let known: Vec<_> = known.filter(|(_, models)| !models.is_empty()).collect();
        if known.iter().map(|(_, models)| models.len()).sum::<usize>() < 2 {
            return None;
        }
        let mut shown = vec![0; known.len()];
        let mut left = room;
        loop {
            let before = left;
            for ((_, models), shown) in known.iter().zip(&mut shown) {
                let next = models.get(*shown).map(|model| model.name.len() + 2);
                if let Some(size) = next.filter(|size| *size <= left) {
                    left -= size;
                    *shown += 1;
                }
            }
            if left == before {
                break;
            }
        }
        let lines = known.iter().zip(shown).map(|((label, models), shown)| {
            let names: Vec<&str> = models[..shown].iter().map(|model| model.name).collect();
            let names = names.join(", ");
            match models.len() - shown {
                0 => format!("{label}: {names}"),
                more if shown == 0 => format!("{label}: {more} models"),
                more => format!("{label}: {names} and {more} more"),
            }
        });
        Some(lines.collect::<Vec<_>>().join("; "))
    }
}

fn words(text: &str) -> Vec<String> {
    let mut words: Vec<String> = Vec::new();
    let mut before = None;
    for letter in text.to_lowercase().chars() {
        let kind = letter.is_alphanumeric().then(|| letter.is_numeric());
        match words.last_mut().filter(|_| kind == before) {
            _ if kind.is_none() => {}
            Some(word) => word.push(letter),
            None => words.push(letter.into()),
        }
        before = kind;
    }
    words
}

fn is_number(word: &str) -> bool {
    word.starts_with(char::is_numeric)
}

fn fits(own: &str, word: &str) -> bool {
    own == word || (!is_number(word) && own.starts_with(word))
}

fn is_called(provider: &Provider, written: &str) -> bool {
    let known = &provider.known;
    [&known.slug, &known.label, &known.name]
        .iter()
        .any(|name| name.to_lowercase() == written)
}

fn candidates<'a>(provider: &'a Provider, bounds: &Bounds) -> Vec<Candidate<'a>> {
    if !provider.usable() {
        return Vec::new();
    }
    let known = &provider.known;
    let models = provider.saved.models.iter();
    let models =
        models.filter(|model| provider.uses_tools(model) && bounds.has(known.kind, &model.id));
    let mut found: Vec<_> = models
        .map(|model| {
            let id = format!("{}/{}", known.slug, model.id);
            let title = model.name.as_deref().unwrap_or_default();
            Candidate {
                words: words(&format!("{} {} {id} {title}", known.label, known.name)),
                name: provider.shortest_name(&model.id),
                favourite: known.favourites.iter().position(|best| *best == model.id),
                id,
            }
        })
        .collect();
    found.sort_by_key(|model| model.favourite.unwrap_or(usize::MAX));
    found
}
