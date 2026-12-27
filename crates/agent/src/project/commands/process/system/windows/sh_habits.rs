use crate::project::commands::process::system::windows::QUOTES;

const DOUBLE_QUOTES: [char; 4] = ['"', '“', '”', '„'];
const ESCAPE: char = '`';
const NOWHERE: &str = "/dev/null";
const BOTH_TOGETHER: &str = "2>&1";
const TAKEN_AS_IT_IS: [&str; 5] = ["@'", "@\"", "<#", "#>", "--%"];

#[derive(Clone, Copy, PartialEq)]
enum Mark {
    Plain,
    Deep,
    Quoted,
}

#[derive(Clone, Copy, PartialEq)]
enum Joint {
    Next(char),
    And,
    Or,
}

struct Part {
    joint: Option<Joint>,
    text: String,
}

pub fn in_powershell(text: &str) -> String {
    told_apart(text).map_or_else(|| text.to_owned(), |parts| together(&parts))
}

fn together(parts: &[Part]) -> String {
    let told = parts.iter().map(|part| {
        let text = &part.text;
        match part.joint {
            None => text.clone(),
            Some(Joint::Next(end)) => format!("{end}{text}"),
            Some(Joint::And) => format!("; if ($?) {{ {} }}", text.trim()),
            Some(Joint::Or) => format!("; if (-not $?) {{ {} }}", text.trim()),
        }
    });
    told.collect()
}

fn told_apart(text: &str) -> Option<Vec<Part>> {
    if TAKEN_AS_IT_IS.iter().any(|mark| text.contains(mark)) {
        return None;
    }
    let chars: Vec<char> = text.chars().collect();
    let marks = marks(&chars)?;
    let mut parts = Vec::new();
    let (mut joint, mut start, mut at) = (None, 0, 0);
    while at < chars.len() {
        let next = (marks[at] == Mark::Plain).then(|| joint_at(&chars[at..]));
        let Some((found, length)) = next.flatten() else {
            at += 1;
            continue;
        };
        parts.push(part(joint, &chars[start..at], &marks[start..at])?);
        at += length;
        if matches!(found, Joint::And | Joint::Or) {
            let blank = chars[at..].iter().take_while(|c| c.is_whitespace());
            at += blank.count();
        }
        (joint, start) = (Some(found), at);
    }
    parts.push(part(joint, &chars[start..], &marks[start..])?);
    Some(parts)
}

fn joint_at(rest: &[char]) -> Option<(Joint, usize)> {
    match rest {
        ['&', '&', ..] => Some((Joint::And, 2)),
        ['|', '|', ..] => Some((Joint::Or, 2)),
        [end @ (';' | '\n'), ..] => Some((Joint::Next(*end), 1)),
        _ => None,
    }
}

fn part(joint: Option<Joint>, chars: &[char], marks: &[Mark]) -> Option<Part> {
    let mut text = without_nowhere(chars, marks);
    let trimmed = text.trim();
    let is_in_a_chain = matches!(joint, Some(Joint::And | Joint::Or));
    if is_in_a_chain && (trimmed.is_empty() || trimmed.ends_with('|')) {
        return None;
    }
    let ways_out = chars.iter().zip(marks);
    let ways_out = ways_out.filter(|(c, mark)| **c == '>' && **mark != Mark::Quoted);
    if ways_out.count() == 1
        && !trimmed.starts_with('$')
        && let Some(command) = trimmed.strip_suffix(BOTH_TOGETHER)
    {
        text = format!(" {}", command.trim_end());
    }
    Some(Part { joint, text })
}

fn without_nowhere(chars: &[char], marks: &[Mark]) -> String {
    let nowhere: Vec<char> = NOWHERE.chars().collect();
    let mut text = String::with_capacity(chars.len());
    let mut at = 0;
    while at < chars.len() {
        let is_named = marks[at] != Mark::Quoted && chars[at..].starts_with(&nowhere);
        if is_named && text.trim_end().ends_with('>') {
            text += "$null";
            at += nowhere.len();
        } else {
            text.push(chars[at]);
            at += 1;
        }
    }
    text
}

fn marks(chars: &[char]) -> Option<Vec<Mark>> {
    let mut marks = vec![Mark::Quoted; chars.len()];
    let mut open: Vec<char> = Vec::new();
    let mut at = 0;
    while at < chars.len() {
        let c = chars[at];
        if c == ESCAPE {
            at += 2;
            continue;
        }
        if open.last() == Some(&'"') {
            if DOUBLE_QUOTES.contains(&c) {
                open.pop();
            } else if c == '$' && chars.get(at + 1) == Some(&'(') {
                open.push('(');
                at += 1;
            }
            at += 1;
            continue;
        }
        let before = at.checked_sub(1).map(|before| chars[before]);
        let begins = before.is_none_or(|before| before.is_whitespace() || before == ';');
        if c == '#' && begins {
            at += chars[at..].iter().take_while(|c| **c != '\n').count();
            continue;
        }
        if QUOTES.contains(&c) {
            let rest = &chars[at + 1..];
            at += rest.iter().position(|c| QUOTES.contains(c))? + 2;
            continue;
        }
        if DOUBLE_QUOTES.contains(&c) {
            open.push('"');
            at += 1;
            continue;
        }
        if matches!(c, ')' | '}' | ']') {
            open.pop()?;
        }
        marks[at] = if open.is_empty() {
            Mark::Plain
        } else {
            Mark::Deep
        };
        if matches!(c, '(' | '{' | '[') {
            open.push(c);
        }
        at += 1;
    }
    open.is_empty().then_some(marks)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_that_depend_on_each_other_do_so_in_powershell_too() {
        let told = |text: &str| in_powershell(text);
        assert_eq!(
            told("cd app && npm start"),
            "cd app ; if ($?) { npm start }"
        );
        assert_eq!(
            told("a && b || echo \"no && \" ; c"),
            "a ; if ($?) { b }; if (-not $?) { echo \"no && \" }; c"
        );
        assert_eq!(told("a &&\n  b\nc"), "a ; if ($?) { b }\nc");
        assert_eq!(
            told("ls 2>/dev/null || b"),
            "ls 2>$null ; if (-not $?) { b }"
        );
        assert_eq!(told("a 2>&1 && b 2>&1"), " a; if ($?) { b }");
        let quoted = "git commit -m \"it’s $(Get-Date -Format \"dd\") && more\"";
        assert_eq!(
            told(&format!("{quoted} && b")),
            format!("{quoted} ; if ($?) {{ b }}")
        );
    }

    #[test]
    fn everything_else_stays_as_it_was_written() {
        for text in [
            "npm start",
            "cmd /c \"a && b\"",
            "Write-Output 'a && b'; b",
            "# a && b\nc",
            "if ($a) { b } else { c }",
            "$all = npm test 2>&1",
            "npm test 2>&1 | Select-Object -Last 3",
            "npm test > all.txt 2>&1",
            "wsl bash -c 'a 2>/dev/null && b'",
            "echo @'\na && b\n'@",
            "a && ",
            "a && b |",
            "echo \"never closed && b",
        ] {
            assert_eq!(in_powershell(text), text);
        }
    }
}
