use common::SearchEngine;
use serde_json::Value;

use crate::web::search::Found;

pub(super) fn read(
    engine: SearchEngine,
    has_key: bool,
    body: &str,
) -> Result<Vec<Found>, &'static str> {
    if engine == SearchEngine::Exa && !has_key {
        return from_tool(body);
    }
    let answer: Value = serde_json::from_str(body).map_err(|_| "it isn't JSON")?;
    let list = match engine {
        SearchEngine::Exa | SearchEngine::Tavily => &answer["results"],
        SearchEngine::Brave => &answer["web"]["results"],
    };
    let list = list.as_array().into_iter().flatten();
    let found = list.map(|one| Found {
        title: text(&one["title"]),
        address: text(&one["url"]),
        text: match engine {
            SearchEngine::Exa => several(&one["highlights"]),
            SearchEngine::Tavily => text(&one["content"]),
            SearchEngine::Brave => text(&one["description"]),
        },
    });
    Ok(found.filter(|one| !one.address.is_empty()).collect())
}

fn text(value: &Value) -> String {
    value.as_str().unwrap_or_default().trim().to_owned()
}

fn several(value: &Value) -> String {
    let parts = value.as_array().into_iter().flatten();
    parts.map(text).collect::<Vec<_>>().join("\n")
}

fn from_tool(body: &str) -> Result<Vec<Found>, &'static str> {
    let said = body.lines().filter_map(|line| line.strip_prefix("data:"));
    let mut said = said.chain([body]).map(str::trim);
    let answer = said.find_map(|part| serde_json::from_str::<Value>(part).ok());
    let answer = answer.ok_or("it isn't JSON")?;
    let result = &answer["result"];
    if !answer["error"].is_null() || result["isError"] == true {
        return Err("it says that something went wrong");
    }
    let parts = result["content"].as_array().into_iter().flatten();
    let parts: Vec<String> = parts.map(|part| text(&part["text"])).collect();
    Ok(in_text(&parts.join("\n")))
}

fn in_text(all: &str) -> Vec<Found> {
    let lines: Vec<&str> = all.lines().collect();
    let begins = |at: usize| {
        let next = lines.get(at + 1).copied().unwrap_or_default();
        lines[at].starts_with("Title:") && next.starts_with("URL:")
    };
    let starts: Vec<usize> = (0..lines.len()).filter(|at| begins(*at)).collect();
    let ends = starts.iter().skip(1).copied().chain([lines.len()]);
    let found = starts.iter().zip(ends).map(|(start, end)| {
        let after = |line: &str, name: &str| line[name.len()..].trim().to_owned();
        let rest = lines[start + 2..end].iter().skip_while(|line| {
            let known = ["Published:", "Author:", "Highlights:", "Text:"];
            known.iter().any(|name| line.starts_with(name))
        });
        let rest: Vec<&str> = rest.copied().collect();
        Found {
            title: after(lines[*start], "Title:"),
            address: after(lines[start + 1], "URL:"),
            text: rest
                .join("\n")
                .trim_end_matches(['-', '\n', ' '])
                .to_owned(),
        }
    });
    found.collect()
}
