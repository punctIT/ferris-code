use super::*;

fn url(text: &str) -> Url {
    Url::parse(text).unwrap()
}

#[test]
fn it_looks_where_the_standard_says() {
    let server = url("https://a.b/team/mcp?x=1");
    let told = Challenge {
        metadata: Some("https://a.b/told".into()),
        ..Challenge::default()
    };
    assert_eq!(about_the_server(&server, &told), ["https://a.b/told"]);
    assert_eq!(
        about_the_server(&server, &Challenge::default()),
        [
            "https://a.b/.well-known/oauth-protected-resource/team/mcp",
            "https://a.b/.well-known/oauth-protected-resource",
        ]
    );
    assert_eq!(
        about_the_site("https://c.d/tenant/"),
        [
            "https://c.d/.well-known/oauth-authorization-server/tenant",
            "https://c.d/.well-known/openid-configuration/tenant",
            "https://c.d/tenant/.well-known/openid-configuration",
        ]
    );
    assert_eq!(about_the_site("https://c.d").len(), 2);
    assert_eq!(named_as(&server), "https://a.b/team/mcp");
    assert_eq!(named_as(&url("https://a.b/")), "https://a.b");
}

#[test]
fn a_server_only_speaks_for_itself() {
    let server = url("https://a.b/team/mcp");
    for good in ["https://a.b", "https://a.b/team/", "https://a.b/team/mcp"] {
        assert!(covers(good, &server), "{good}");
    }
    for wrong in [
        "https://a.c",
        "http://a.b",
        "https://a.b/tea",
        "https://a.b/other",
        "x",
    ] {
        assert!(!covers(wrong, &server), "{wrong}");
    }
}

#[test]
fn it_asks_only_for_what_is_needed() {
    let mut places = Places {
        scopes: vec!["read".into(), "write".into()],
        ..Places::default()
    };
    let plain = Challenge::default();
    assert_eq!(places.scope(&plain, Some("old")).unwrap(), "read write");
    places.refreshes = true;
    let more = Challenge {
        scope: Some("write admin".into()),
        too_little: true,
        ..Challenge::default()
    };
    let asked = places.scope(&more, Some("read write")).unwrap();
    assert_eq!(asked, "read write admin offline_access");
    assert_eq!(Places::default().scope(&plain, None), None);
}

#[test]
fn the_answer_has_to_come_from_the_same_site() {
    let mut places = Places {
        issuer: "https://c.d".into(),
        ..Places::default()
    };
    assert!(places.sent(None) && places.sent(Some("https://c.d")));
    assert!(!places.sent(Some("https://evil.example")));
    places.says_who = true;
    assert!(!places.sent(None));
}
