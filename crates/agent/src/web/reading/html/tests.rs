use crate::web::reading::html::*;

fn page(html: &str) -> Read {
    let address = Url::parse("https://docs.example.com/guide/start.html").unwrap();
    read(html, &address)
}

fn text(html: &str) -> String {
    page(html).text
}

#[test]
fn a_page_becomes_text_with_its_shape() {
    let html = r##"<!DOCTYPE html><!-- <p>no --><html><head>
        <title>Start &mdash; Example
        </title><style>p { color: red }</style><script>if (a < b) "<p>x</p>"</script></head>
        <body><h1>Getting <em>started</em><a class="headerlink" href="#s">¶</a></h1>
        <p>Install   it,
        then read <a href="../api/list.html#all">the <b>API</b></a> or
        <a href="https://other.org/a?b=1&amp;c=2">this</a>.</p>
        <ul><li>One<li><p>Two</p><ol start=3><li>Deep</li><li>More</li></ol></li></ul>
        <p>Press <kbd>Ctrl</kbd>+<kbd>K</kbd>.<br>Done<img src=a.png alt="A cat"></p>
        <blockquote><p>Quoted</p><p>Twice</p></blockquote>
        <dl><dt>name</dt><dd>What it is</dd></dl></body></html>"##;
    let read = page(html);
    assert_eq!(read.title.as_deref(), Some("Start — Example"));
    let expected = "\
# Getting started

Install it, then read [the API](/api/list.html) or [this](https://other.org/a?b=1&c=2).

- One
- Two
  3. Deep
  4. More

Press `Ctrl`+`K`.
Done [image: A cat]

> Quoted
>
> Twice

name
  What it is";
    assert_eq!(read.text, expected);
}

#[test]
fn code_keeps_its_lines_and_its_language() {
    let html = "<p>Run:</p><div class='highlight-python'><pre class=\"language-python\"><code>\
        <span>def</span> a():\n    return <i>1</i> &lt; 2\n\n</code></pre></div><p>End";
    let expected = "Run:\n\n```python\ndef a():\n    return 1 < 2\n```\n\nEnd";
    assert_eq!(text(html), expected);
    let fenced = text("<pre><code class='lang-md'>```\nx\n```</code></pre>");
    assert_eq!(fenced, "~~~md\n```\nx\n```\n~~~");
    assert_eq!(text("<pre>\n</pre>x<pre>open"), "x\n\n```\nopen\n```");
}

#[test]
fn a_table_has_its_rows_on_lines() {
    let html = "<table><thead><tr><th>Name<th>Type</thead><tr><td><p>id</p><p>key</p></td>\
        <td><code>int</code></td></tr><tr><td></td><td></td></tr><tr><td>b<td></table>after";
    assert_eq!(text(html), "Name | Type\nid key | `int`\nb\n\nafter");
}

#[test]
fn only_the_story_is_kept() {
    let story = "word ".repeat(60);
    let around = "<nav><ul><li><a href=/a>Menu</a></ul></nav><aside>Advert</aside>";
    let html = format!(
        "<body><header>Site</header>{around}<div role=main><div>{story}</div>\
         <aside>Note</aside><button>Copy</button></div><p>Below</p><footer>Legal</footer>"
    );
    assert_eq!(text(&html), format!("{}\nNote", story.trim()));
    let html = format!("<p>Top</p><article>{story}</article><article>Second</article>");
    assert_eq!(text(&html), format!("{}\n\nSecond", story.trim()));
    let html = format!("{around}<main></main><p>All of it is here</p>");
    assert_eq!(text(&html), "All of it is here");
}

#[test]
fn what_people_do_not_see_is_left_out() {
    let html = "<p>Seen</p><p hidden>one<p>two</p><div style='color:red; Display : none !important'>\
        three<div>four</div>five</div><span aria-hidden=\"true\">six</span><input hidden>\
        <template><p>seven</p></template><p style=\"display:block\">eight</p>";
    assert_eq!(text(html), "Seen\n\ntwo\n\neight");
}

#[test]
fn letters_written_as_names_are_read() {
    let html = "&lt;b&gt; &amp;amp; &copy; caf&eacute; &#259;&#x21B; &#147;x&#148; &nope; \
        AT&T a&b=1 &hellip;&nbsp;&rarr; &#0; &#xD800; &amp";
    let expected = "<b> &amp; © café ăț “x” &nope; AT&T a&b=1 … → &#0; &#xD800; &";
    assert_eq!(text(html), expected);
}

#[test]
fn broken_pages_are_read_as_far_as_they_go() {
    for (html, expected) in [
        ("", ""),
        ("just text", "just text"),
        ("ș<", "ș<"),
        ("a < b <3 </ >", "a < b <3 </ >"),
        ("<p", ""),
        ("<p class=\"x", ""),
        ("<!-- never closed <p>x", ""),
        ("x<script>never closed", "x"),
        ("</p></ul></table></pre></blockquote>x", "x"),
        ("<a href=/x>one<a href='javascript:y()'>two", "[one](/x)two"),
        ("<td>a<td>b", "a b"),
        ("<h2></h2>x", "x"),
        ("<a href='start.html#top'>Top</a>", "Top"),
        ("<ș ă=\"â\">x</ș>", "<ș ă=\"â\">x</ș>"),
        (
            "<a href=\"https://x.org/\">https://x.org</a>",
            "https://x.org",
        ),
        (
            "<a href=/b><h3>Card</h3><p>About</p></a>",
            "### Card\n\nAbout (/b)",
        ),
    ] {
        assert_eq!(text(html), expected, "{html}");
    }
}

#[test]
fn a_page_made_to_be_slow_is_not() {
    let started = std::time::Instant::now();
    for piece in [
        "<div>",
        "<a href=x>",
        "<blockquote>",
        "<table><tr><td>",
        "<li>",
        "<ul>",
        "<",
        "&",
        "<p hidden>",
        "<!--",
        "<pre>",
        "</div",
        "<b a",
        "<script>",
        "<code>`",
    ] {
        let _ = text(&piece.repeat(200_000));
    }
    let _ = text(&format!("<p {}>x", "a=b c1 ".repeat(200_000)));
    let _ = text(&"<blockquote>a</blockquote>".repeat(50_000));
    assert!(started.elapsed().as_secs() < 20, "{:?}", started.elapsed());
}
