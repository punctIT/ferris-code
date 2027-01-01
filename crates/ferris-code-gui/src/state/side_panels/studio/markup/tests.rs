use super::*;

const PAGE: &str = "<!doctype html>\n<html><head><title>a < b</title><style>p > b {}</style></head>\n<body class='a>b'>\n<ul><li>One<li>Two <b>big</b></ul><p>Hi &amp; bye<div>\n  Save <svg viewBox=\"0 0 1 1\"><path d=\"M0\"/></svg>\n</div><img src=x><!-- <i> --></body></html>";

fn part<'a>(page: &'a str, markup: &Markup, name: &str) -> &'a str {
    let part = markup.parts.iter().find(|part| part.name == name).unwrap();
    &page[part.whole()]
}

#[test]
fn parts_are_found_as_a_browser_finds_them() {
    let markup = Markup::read(PAGE);
    let names: Vec<&str> = markup.parts.iter().map(|p| p.name.as_str()).collect();
    let expected = [
        "html", "head", "title", "style", "body", "ul", "li", "li", "b", "p", "div", "svg", "path",
        "img",
    ];
    assert_eq!(names, expected);
    assert_eq!(part(PAGE, &markup, "li"), "<li>One");
    assert_eq!(&PAGE[markup.parts[7].whole()], "<li>Two <b>big</b>");
    assert_eq!(part(PAGE, &markup, "p"), "<p>Hi &amp; bye");
    assert_eq!(part(PAGE, &markup, "path"), "<path d=\"M0\"/>");
    assert_eq!(part(PAGE, &markup, "img"), "<img src=x>");
    assert!(part(PAGE, &markup, "body").ends_with("</body>"));
    assert_eq!(markup.parts[8].parent, Some(7));
    assert_eq!(markup.parts[13].parent, Some(4));
}

#[test]
fn numbers_and_scripts_go_to_the_right_place() {
    let markup = Markup::read(PAGE);
    let numbered = markup.numbered(PAGE);
    assert!(numbered.contains("<body data-ferris=\"4\" class='a>b'>"));
    assert!(numbered.contains("<img data-ferris=\"13\" src=x>"));
    let with = |page: &str| Markup::read(page).with_script(page, "x");
    assert!(with(PAGE).contains("<head><script>x</script><title>"));
    assert_eq!(
        with("<!doctype html><p>a"),
        "<!doctype html><script>x</script><p>a"
    );
    assert_eq!(with("<p>a"), "<script>x</script><p>a");
}

#[test]
fn a_part_knows_what_is_in_it() {
    let markup = Markup::read(PAGE);
    let inside = |i| markup.inside(i).map(|inside| &PAGE[inside]);
    assert_eq!(inside(6), Some("One"));
    assert_eq!(inside(7), Some("Two <b>big</b>"));
    assert_eq!(inside(13), None);
    assert_eq!(inside(99), None);
    assert_eq!(markup.words(PAGE, 7), "Two big");
    assert_eq!(markup.words(PAGE, 5), "One Two big");
    assert_eq!(markup.words(PAGE, 9), "Hi & bye");
    assert_eq!(markup.words(PAGE, 13), "");
}

#[test]
fn new_parts_go_to_the_end_of_the_page() {
    let end = |page: &str| Markup::read(page).end_of_page(page);
    assert!(PAGE[end(PAGE)..].starts_with("</body>"));
    assert_eq!(end("<p>a"), 4);
    assert_eq!(end("<html><body><p>a</html>"), 16);
}

#[test]
fn a_page_says_how_wide_it_is() {
    let width = |content: &str| {
        let page = format!("<meta charset=utf-8><meta name=\"viewport\" content=\"{content}\">");
        Markup::read(&page).width(&page)
    };
    assert_eq!(width("width=390, initial-scale=1"), Some(390));
    assert_eq!(width("width=device-width"), None);
    assert_eq!(width("width=9"), None);
    assert_eq!(Markup::read(PAGE).width(PAGE), None);
}

#[test]
fn broken_pages_do_no_harm() {
    for page in [
        "<", "</", "<p", "<p a=\"", "<!--", "<script>", "</b></p>", "a<b<c", "<a/><",
    ] {
        let markup = Markup::read(page);
        let _ = markup.numbered(page);
        for i in 0..markup.parts.len() {
            let _ = &page[markup.parts[i].whole()];
            let _ = markup.words(page, i);
        }
    }
    for end in 0..PAGE.len() {
        let page = &PAGE[..end];
        let _ = Markup::read(page).numbered(page);
    }
}
