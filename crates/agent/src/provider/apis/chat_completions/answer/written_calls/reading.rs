use serde_json::Value;

use crate::provider::apis::chat_completions::answer::written_calls::json;
use crate::provider::{Call, ToolSpec};

const FIRST_KEYS: [&str; 5] = ["name", "function", "type", "arguments", "tool_calls"];

pub(super) enum Read<'t> {
    Text,
    Unsure,
    Calls { calls: Vec<Call>, written: &'t str },
}

pub(super) fn read<'t>(body: &'t str, tools: &[ToolSpec]) -> Read<'t> {
    if !may_be_a_call(body, tools) {
        return Read::Text;
    }
    let Some(length) = json::length(body) else {
        return Read::Unsure;
    };
    let written = &body[..length];
    let value: Option<Value> = serde_json::from_str(written)
        .or_else(|_| serde_json::from_str(&json::tidied(written)))
        .ok();
    let calls = match value {
        Some(value) => calls_in(&value, tools),
        None => broken(written, tools).map(|call| vec![call]),
    };
    calls.map_or(Read::Text, |calls| Read::Calls { calls, written })
}

pub(super) fn broken(body: &str, tools: &[ToolSpec]) -> Option<Call> {
    if !may_be_a_call(body, tools) || !body.contains("\"arguments\"") {
        return None;
    }
    let (_, after) = body.split_once("\"name\"")?;
    let name = quoted(after.trim_start().strip_prefix(':')?.trim_start())?.0;
    is_offered(name, tools).then(|| call(name, body.to_owned()))
}

fn may_be_a_call(body: &str, tools: &[ToolSpec]) -> bool {
    let object = body.strip_prefix('[').map_or(body, str::trim_start);
    if object.is_empty() {
        return true;
    }
    let Some(inside) = object.strip_prefix('{').map(str::trim_start) else {
        return false;
    };
    if inside.is_empty() {
        return true;
    }
    let Some((key, after)) = quoted(inside) else {
        let start = inside.strip_prefix('"');
        return start.is_some_and(|start| FIRST_KEYS.iter().any(|key| key.starts_with(start)));
    };
    let after = after.trim_start().trim_start_matches(':').trim_start();
    let value = quoted(after).map(|(value, _)| value);
    match key {
        "name" => value.is_none_or(|name| is_offered(name, tools)),
        "type" => value.is_none_or(|kind| kind == "function"),
        key => FIRST_KEYS.contains(&key),
    }
}

fn quoted(text: &str) -> Option<(&str, &str)> {
    text.strip_prefix('"')?.split_once('"')
}

fn calls_in(value: &Value, tools: &[ToolSpec]) -> Option<Vec<Call>> {
    if let Some(list) = value.as_array().or_else(|| value["tool_calls"].as_array()) {
        let calls: Option<Vec<_>> = list.iter().map(|value| calls_in(value, tools)).collect();
        return calls.map(|calls| calls.concat()).filter(|c| !c.is_empty());
    }
    if value["function"].is_object() {
        return calls_in(&value["function"], tools);
    }
    let name = value["name"].as_str().or(value["function"].as_str())?;
    let arguments = value.get("arguments").or(value.get("parameters"))?;
    let arguments = match arguments {
        Value::String(text) => text.clone(),
        Value::Object(_) => arguments.to_string(),
        _ => return None,
    };
    is_offered(name, tools).then(|| vec![call(name, arguments)])
}

fn is_offered(name: &str, tools: &[ToolSpec]) -> bool {
    tools.iter().any(|tool| tool.name == name)
}

fn call(name: &str, arguments: String) -> Call {
    Call {
        id: String::new(),
        name: name.to_owned(),
        arguments,
    }
}
