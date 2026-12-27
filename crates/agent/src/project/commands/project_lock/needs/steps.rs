const ENDINGS: [&str; 4] = [".exe", ".cmd", ".bat", ".ps1"];

pub fn steps(command: &str) -> Vec<Vec<String>> {
    let mut steps = vec![vec![String::new()]];
    let mut quote = None;
    for c in command.chars() {
        let last = steps.last_mut().and_then(|words| words.last_mut());
        match (quote, c) {
            (Some(open), _) if open == c => quote = None,
            (None, '"' | '\'') => quote = Some(c),
            (None, ';' | '|' | '\n' | '{' | '}' | '(' | ')') => steps.push(vec![String::new()]),
            (None, '&') if last.as_ref().is_some_and(|word| word.is_empty()) => {
                steps.push(vec![String::new()]);
            }
            (None, _) if c.is_whitespace() => {
                if let Some(words) = steps.last_mut() {
                    words.push(String::new());
                }
            }
            _ => {
                if let Some(word) = last {
                    word.push(c);
                }
            }
        }
    }
    for words in &mut steps {
        words.retain(|word| !word.is_empty());
    }
    steps
}

pub fn name(word: &str) -> String {
    let name = word.rsplit(['/', '\\']).next().unwrap_or_default();
    let name = name.to_lowercase();
    let short = ENDINGS.iter().find_map(|end| name.strip_suffix(end));
    short.map(str::to_owned).unwrap_or(name)
}
