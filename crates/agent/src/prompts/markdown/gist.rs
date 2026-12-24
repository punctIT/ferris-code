pub fn gist(body: &str) -> String {
    let lines = body.lines().map(str::trim).filter(|line| !line.is_empty());
    let mut lines = lines.peekable();
    let title = lines.peek().copied().unwrap_or_default();
    let said = lines.find(|line| is_a_sentence(line));
    let title = title.trim_start_matches(['#', '-', '*', ' ']);
    said.unwrap_or(title).to_owned()
}

fn is_a_sentence(line: &str) -> bool {
    let number = line.trim_start_matches(|c: char| c.is_ascii_digit());
    let is_step = number.len() < line.len() && number.starts_with(['.', ')']);
    !is_step && !line.starts_with(['#', '-', '*', '|', '`', '<', '>'])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_sentence_says_what_a_page_is_about() {
        for (body, about) in [
            ("Look at $0.\nThen stop.", "Look at $0."),
            ("# Release\n\nShips a version.\n", "Ships a version."),
            ("# Tester (QA)\n## Role\nTests it.\n1. Run", "Tests it."),
            ("# Release\n## Steps\n1. Build\n- Test\n", "Release"),
            ("\n- Build\n- Test", "Build"),
            ("", ""),
        ] {
            assert_eq!(gist(body), about, "{body}");
        }
    }
}
