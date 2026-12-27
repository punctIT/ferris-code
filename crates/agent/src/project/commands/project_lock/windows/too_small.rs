const NEED_MORE: [&str; 14] = [
    "docker",
    "docker-compose",
    "podman",
    "npm",
    "npx",
    "pnpm",
    "pnpx",
    "yarn",
    "corepack",
    "bun",
    "bunx",
    "bash",
    "sh",
    "fastapi",
];
const SERVER: &str = "uvicorn";
const SPLITS_IN_MORE: [&str; 2] = ["--reload", "--workers"];
const ENDINGS: [&str; 4] = [".exe", ".cmd", ".bat", ".ps1"];

pub fn never_works_in_the_lock(command: &str) -> bool {
    steps(command).iter().any(|words| {
        let names = words.iter().map(|word| name(word));
        let mut names = names.skip_while(|name| name == "&" || name == ".");
        let first = names.next().unwrap_or_default();
        if NEED_MORE.contains(&first.as_str()) {
            return true;
        }
        let serves = first == SERVER || names.any(|name| name == SERVER);
        let splits = |word: &String| {
            let mut ways = SPLITS_IN_MORE.iter();
            ways.any(|way| word.starts_with(way))
        };
        serves && words.iter().any(splits)
    })
}

fn steps(command: &str) -> Vec<Vec<String>> {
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

fn name(word: &str) -> String {
    let name = word.rsplit(['/', '\\']).next().unwrap_or_default();
    let name = name.to_lowercase();
    let short = ENDINGS.iter().find_map(|end| name.strip_suffix(end));
    short.map(str::to_owned).unwrap_or(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn programs_that_need_more_are_known_by_name() {
        for command in [
            "docker compose up -d mongodb",
            "cd C:\\app && docker compose ps 2>&1",
            "cd 'my app'; npm start",
            "& \"C:\\Program Files\\Docker\\docker.exe\" ps",
            "echo hi | bash",
            "if (Test-Path a) { npx vite }",
            "cd a && .venv\\Scripts\\python -m uvicorn app:app --reload --port 8000",
            ".venv/Scripts/uvicorn.exe app:app --workers=2",
        ] {
            assert!(never_works_in_the_lock(command), "{command}");
        }
    }

    #[test]
    fn others_are_tried_in_the_lock_first() {
        for command in [
            "",
            "cargo test",
            "python -m uvicorn app:app --port 8000",
            "echo \"a; npm start\"",
            "Get-Content docker.txt",
            "git commit -m 'npm start'",
            "node server.js",
            "Get-Process docker",
            "npm-check",
        ] {
            assert!(!never_works_in_the_lock(command), "{command}");
        }
    }
}
