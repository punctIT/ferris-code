use super::*;

const TEXT: &str = "\
class Shop:
    def open(self):
        self.lights = \"on\"

        self.doors = 2
    def close(self):
        self.lights = \"off\"
";

fn changed(old: &str, new: &str) -> Option<String> {
    let found = find(TEXT, old, new);
    let [only] = &found[..] else {
        return None;
    };
    let mut text = TEXT.to_owned();
    text.replace_range(only.at.clone(), &only.new);
    Some(text)
}

#[test]
fn spaces_at_the_end_of_lines_dont_matter() {
    let expected = TEXT.replace("doors = 2", "doors = 3");
    let old = "        self.lights = \"on\"  \n  \n        self.doors = 2 \n";
    let new = "        self.lights = \"on\"\n\n        self.doors = 3\n";
    assert_eq!(changed(old, new), Some(expected));
}

#[test]
fn text_moved_to_the_side_is_moved_back() {
    let expected = TEXT.replace(
        "    def close(self):\n        self.lights = \"off\"",
        "    def close(self):\n        self.lights = \"dim\"\n\n        self.doors = 0",
    );
    let old = "def close(self):\n    self.lights = \"off\"";
    let new = "def close(self):\n    self.lights = \"dim\"\n\n    self.doors = 0";
    assert_eq!(changed(old, new), Some(expected.clone()));
    let deeper = |text: &str| {
        let lines = text.lines().map(|line| match line {
            "" => String::new(),
            line => format!("        {line}"),
        });
        lines.collect::<Vec<_>>().join("\n")
    };
    assert_eq!(changed(&deeper(old), &deeper(new)), Some(expected));
    assert_eq!(changed(&deeper(old), new), None);
    assert_eq!(changed("def open(self):\nself.lights = \"on\"", "x"), None);
}

#[test]
fn copied_line_numbers_are_left_out() {
    let expected = TEXT.replace("doors = 2", "doors = 4");
    let new = "        self.doors = 4";
    for old in ["5\t        self.doors = 2", "  5: self.doors = 2"] {
        let new = if old.contains('\t') { new } else { new.trim() };
        assert_eq!(changed(old, new), Some(expected.clone()));
    }
    let new = "5\t        self.doors = 4\n";
    assert_eq!(changed("5\t        self.doors = 2\n", new), Some(expected));
}

#[test]
fn typographic_letters_become_the_ones_in_the_file() {
    let expected = TEXT.replace("\"off\"", "\"dim\"");
    let old = "self.lights = \u{201c}off\u{201d}";
    let new = "self.lights = \u{201c}dim\u{201d}";
    assert_eq!(changed(old, new), Some(expected));
}

#[test]
fn a_line_can_be_taken_out_whole() {
    let expected = TEXT.replace("        self.doors = 2\n", "");
    assert_eq!(changed("self.doors = 2\n", ""), Some(expected));
    assert_eq!(find(TEXT, "\n \n", "x"), []);
    assert_eq!(find("a = 1\nb\n  a = 1 \n", "a = 1", "a = 2").len(), 2);
}

#[test]
fn the_closest_place_is_shown() {
    let old = "    def open(self):\n        self.lights = \"bright\"\n";
    let shown = closest(TEXT, old).unwrap();
    assert!(shown.starts_with("1\tclass Shop:\n2\t    def open(self):\n3\t"));
    assert_eq!(shown.lines().count(), 4);
    let shown = closest(TEXT, "self.lights.set(\"off\")").unwrap();
    assert!(shown.contains("7\t        self.lights = \"off\""));
    assert_eq!(closest(TEXT, "import nothing"), None);
    assert_eq!(closest("", "a"), None);
}
