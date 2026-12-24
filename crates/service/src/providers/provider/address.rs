use agent::provider::is_near;
use common::Speaks;

use crate::providers::models::catalog::Known;

const PATHS: [&str; 4] = ["/chat/completions", "/completions", "/messages", "/models"];

pub(in crate::providers) fn complete(typed: &str, known: &Known) -> Option<String> {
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

pub(in crate::providers) fn of_own(typed: &str, speaks: Speaks) -> Option<String> {
    let typed = typed.trim().trim_end_matches('/');
    let shorter = PATHS.iter().find_map(|path| typed.strip_suffix(path));
    let typed = shorter.unwrap_or(typed);
    let (scheme, rest) = match typed.split_once("://") {
        Some((scheme, rest)) => (Some(scheme), rest),
        None => (None, typed),
    };
    let (host, path) = rest.split_once('/').unwrap_or((rest, ""));
    if host.is_empty() || host.ends_with(':') {
        return None;
    }
    let name = host.rsplit_once(':').map_or(host, |(name, _)| name);
    let near = is_near(name) || name == "127.0.0.1";
    let scheme = scheme.unwrap_or(if near { "http" } else { "https" });
    let path = match speaks {
        Speaks::OpenAi if path.is_empty() => "v1",
        Speaks::OpenAi => path,
        Speaks::Claude => path.strip_suffix("v1").unwrap_or(path),
    };
    let address = format!("{scheme}://{host}/{path}");
    Some(address.trim_end_matches('/').to_owned())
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

    #[test]
    fn the_address_of_your_own_provider_is_completed() {
        let open = |typed: &str| of_own(typed, Speaks::OpenAi).unwrap_or_default();
        for typed in [
            "ai.example.com",
            "https://ai.example.com/",
            " https://ai.example.com/v1/ ",
            "https://ai.example.com/v1/chat/completions",
            "ai.example.com/v1/models",
        ] {
            assert_eq!(open(typed), "https://ai.example.com/v1", "{typed}");
        }
        assert_eq!(open("192.168.1.5:8000"), "http://192.168.1.5:8000/v1");
        assert_eq!(open("localhost:8000/ai"), "http://localhost:8000/ai");
        assert_eq!(open("127.0.0.1:80"), "http://127.0.0.1:80/v1");
        assert_eq!(open("http://ai.example.com"), "http://ai.example.com/v1");
        let claude = |typed: &str| of_own(typed, Speaks::Claude).unwrap_or_default();
        for typed in ["ai.example.com", "https://ai.example.com/v1/messages"] {
            assert_eq!(claude(typed), "https://ai.example.com", "{typed}");
        }
        assert_eq!(
            claude("ai.example.com/claude/v1"),
            "https://ai.example.com/claude"
        );
        assert_eq!(of_own(" ", Speaks::OpenAi), None);
        assert_eq!(of_own("https://", Speaks::OpenAi), None);
    }
}
