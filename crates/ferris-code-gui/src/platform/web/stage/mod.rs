pub const HOST: &str = concat!(
    include_str!("board.html"),
    "<style>",
    include_str!("look/board.css"),
    include_str!("look/parts.css"),
    include_str!("look/tools.css"),
    "</style><script>",
    include_str!("board/view.js"),
    include_str!("board/pages.js"),
    include_str!("board/frames.js"),
    include_str!("parts/finding.js"),
    include_str!("parts/marks.js"),
    include_str!("parts/changes.js"),
    include_str!("parts/writing.js"),
    include_str!("moving/snapping.js"),
    include_str!("moving/steady.js"),
    include_str!("moving/carrying.js"),
    include_str!("moving/sorting.js"),
    include_str!("moving/sizing.js"),
    include_str!("tools/icons.js"),
    include_str!("tools/menu.js"),
    include_str!("tools/dock.js"),
    include_str!("tools/bar.js"),
    include_str!("tools/colours.js"),
    include_str!("tools/pill.js"),
    include_str!("input/hands.js"),
    include_str!("input/wheel.js"),
    include_str!("input/keys.js"),
    include_str!("wire.js"),
    "</script>",
);

pub const GUEST: &str = include_str!("guest.js");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_board_is_one_page_with_one_script() {
        for (tag, count) in [
            ("<script>", 1),
            ("</script", 1),
            ("<style>", 1),
            ("</style", 1),
        ] {
            assert_eq!(HOST.matches(tag).count(), count, "{tag}");
        }
        assert!(HOST.contains("default-src 'none'"));
    }
}
