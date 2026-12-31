use unicode_width::UnicodeWidthChar;

const TAB: &str = "    ";

pub fn columns(c: char) -> usize {
    c.width().unwrap_or(0)
}

pub fn width_of(text: &str) -> usize {
    text.chars().map(columns).sum()
}

pub fn cut(text: &str, most: usize) -> String {
    if width_of(text) <= most {
        return text.to_owned();
    }
    let mut left = most.saturating_sub(1);
    let fits = |c: &char| {
        let wide = columns(*c);
        let fits = wide <= left;
        left = left.saturating_sub(wide);
        fits
    };
    let mut short: String = text.chars().take_while(fits).collect();
    short.truncate(short.trim_end().len());
    if most > 0 {
        short.push('…');
    }
    short
}

pub fn cut_start(text: &str, most: usize) -> String {
    if width_of(text) <= most {
        return text.to_owned();
    }
    let turned: String = text.chars().rev().collect();
    cut(&turned, most).chars().rev().collect()
}

pub fn clean(text: &str) -> String {
    let text = text.replace('\t', TAB);
    text.chars().filter(|c| !c.is_control()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_too_long_is_cut_where_it_fits() {
        assert_eq!(cut("crab", 4), "crab");
        assert_eq!(cut("crabs walk", 6), "crabs…");
        assert_eq!(cut("日本語", 4), "日…");
        assert_eq!(cut("crab", 0), "");
        assert_eq!(cut_start("src/app/main.rs", 8), "…main.rs");
    }

    #[test]
    fn a_line_from_a_program_holds_no_strange_signs() {
        assert_eq!(clean("a\tb\u{1b}[0m"), "a    b[0m");
    }
}
