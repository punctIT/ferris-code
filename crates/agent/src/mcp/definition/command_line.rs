pub fn words(text: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut word = String::new();
    let mut begun = false;
    let mut quote = None;
    for c in text.chars() {
        match quote {
            Some(open) if c == open => quote = None,
            Some(_) => word.push(c),
            None if c == '"' || c == '\'' => {
                quote = Some(c);
                begun = true;
            }
            None if c.is_whitespace() => {
                if begun {
                    words.push(std::mem::take(&mut word));
                    begun = false;
                }
            }
            None => {
                word.push(c);
                begun = true;
            }
        }
    }
    if begun {
        words.push(word);
    }
    words
}

pub fn command_line(command: &str, args: &[String]) -> String {
    let words = [command].into_iter().chain(args.iter().map(String::as_str));
    words.map(quoted).collect::<Vec<_>>().join(" ")
}

fn quoted(word: &str) -> String {
    let plain = |c: char| !c.is_whitespace() && c != '"' && c != '\'';
    if !word.is_empty() && word.chars().all(plain) {
        word.to_owned()
    } else if word.contains('"') {
        format!("'{word}'")
    } else {
        format!("\"{word}\"")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_is_cut_at_spaces_outside_quotes() {
        let cut = words("  npx -y  @scope/server \"C:\\My Work\\app\" '' --name='a \"b\"' ");
        let expected = [
            "npx",
            "-y",
            "@scope/server",
            "C:\\My Work\\app",
            "",
            "--name=a \"b\"",
        ];
        assert_eq!(cut, expected);
        assert!(words("   ").is_empty());
    }

    #[test]
    fn a_command_shown_can_be_read_back() {
        let args = ["-y", "C:\\My Work\\app", "", "say \"hi\""].map(str::to_owned);
        let shown = command_line("npx", &args);
        assert_eq!(shown, "npx -y \"C:\\My Work\\app\" \"\" 'say \"hi\"'");
        assert_eq!(words(&shown)[1..], args);
    }
}
