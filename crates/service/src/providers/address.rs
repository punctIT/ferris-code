use crate::providers::models::catalog::Known;

pub(super) fn complete(typed: &str, known: &Known) -> Option<String> {
    let typed = typed.trim().trim_end_matches('/');
    if typed.is_empty() {
        return None;
    }
    if known.needs_key {
        return Some(typed.to_owned());
    }
    let (scheme, rest) = typed.split_once("://").unwrap_or(("http", typed));
    let (host, path) = rest.split_once('/').unwrap_or((rest, "v1"));
    let usual_port = known.url.rsplit(':').next()?.split('/').next()?;
    let port = if scheme == "https" || host.contains(':') {
        String::new()
    } else {
        format!(":{usual_port}")
    };
    Some(format!("{scheme}://{host}{port}/{path}"))
}

#[cfg(test)]
mod tests {
    use common::ProviderKind;

    use super::*;
    use crate::providers::models::catalog::KNOWN;

    #[test]
    fn the_name_of_a_computer_is_enough() {
        let of = |kind: ProviderKind, typed: &str| {
            let known = KNOWN.iter().find(|known| known.kind == kind).unwrap();
            complete(typed, known)
        };
        let atomic = |typed: &str| of(ProviderKind::AtomicChat, typed).unwrap_or_default();
        for typed in [
            "192.168.1.20",
            "192.168.1.20:1337",
            "http://192.168.1.20:1337",
            " http://192.168.1.20:1337/v1/ ",
        ] {
            assert_eq!(atomic(typed), "http://192.168.1.20:1337/v1");
        }
        assert_eq!(atomic("studio"), "http://studio:1337/v1");
        assert_eq!(atomic("http://studio:80/ai"), "http://studio:80/ai");
        assert_eq!(
            atomic("https://ai.example.com"),
            "https://ai.example.com/v1"
        );
        assert_eq!(atomic(" "), "");
        let ollama = of(ProviderKind::Local, "studio");
        assert_eq!(ollama.as_deref(), Some("http://studio:11434/v1"));
        let proxy = of(ProviderKind::Groq, "https://proxy.example.com/");
        assert_eq!(proxy.as_deref(), Some("https://proxy.example.com"));
    }
}
