use crate::prompts::markdown::shorten;

const LONGEST_NOTE: [usize; 3] = [300, 80, 0];

pub fn catalog<'a, I>(items: I, most_bytes: usize) -> Option<String>
where
    I: Iterator<Item = (&'a str, &'a str)> + Clone,
{
    items.clone().next()?;
    let written = |longest| {
        let lines = items
            .clone()
            .map(|(name, about)| line(name, about, longest));
        lines.collect::<Vec<_>>().join("\n")
    };
    let whole = LONGEST_NOTE.map(written);
    let fits = whole.iter().find(|text| text.len() <= most_bytes);
    Some(match fits {
        Some(text) => text.clone(),
        None => shorten(&whole[LONGEST_NOTE.len() - 1], most_bytes),
    })
}

fn line(name: &str, about: &str, longest: usize) -> String {
    let words: Vec<&str> = about.split_whitespace().collect();
    let words = words.join(" ");
    if longest == 0 || words.is_empty() {
        return format!("- {name}");
    }
    let cut = words.floor_char_boundary(longest);
    let more = if cut < words.len() { "…" } else { "" };
    format!("- {name}: {}{more}", &words[..cut])
}
