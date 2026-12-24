use serde_json::Value;

use crate::mcp::transport::encoded;

pub const FIELD: &str = "x-mcp-header";
const ALLOWED_TYPES: [&str; 3] = ["string", "integer", "boolean"];
const LARGEST: i64 = (1 << 53) - 1;
const IN_A_TOKEN: &str = "!#$%&'*+-.^_`|~";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mirrored {
    header: String,
    path: Vec<String>,
}

impl Mirrored {
    pub fn of(&self, input: &Value) -> Option<(String, String)> {
        let mut value = input;
        for name in &self.path {
            value = value.get(name)?;
        }
        let value = match value {
            Value::String(text) => encoded(text),
            Value::Bool(yes) => yes.to_string(),
            Value::Number(number) => {
                let number = number.as_i64()?;
                (number.abs() <= LARGEST).then(|| number.to_string())?
            }
            _ => return None,
        };
        Some((format!("Mcp-Param-{}", self.header), value))
    }
}

pub fn find(schema: &Value) -> Option<Vec<Mirrored>> {
    let mut found = Vec::new();
    let reached = reach(schema, &mut Vec::new(), &mut found)?;
    if reached != count(schema) {
        return None;
    }
    let mut names: Vec<String> = found.iter().map(|f| f.header.to_lowercase()).collect();
    names.sort();
    names.dedup();
    (names.len() == found.len()).then_some(found)
}

fn reach(schema: &Value, path: &mut Vec<String>, found: &mut Vec<Mirrored>) -> Option<usize> {
    let before = found.len();
    if let Some(properties) = schema["properties"].as_object() {
        for (name, field) in properties {
            path.push(name.clone());
            if let Some(header) = field.get(FIELD) {
                let header = header.as_str().filter(|header| is_token(header))?;
                let kind = field["type"].as_str()?;
                if !ALLOWED_TYPES.contains(&kind) {
                    return None;
                }
                found.push(Mirrored {
                    header: header.to_owned(),
                    path: path.clone(),
                });
            }
            reach(field, path, found)?;
            path.pop();
        }
    }
    Some(found.len() - before)
}

fn count(schema: &Value) -> usize {
    match schema {
        Value::Object(fields) => {
            let own = fields.get(FIELD).is_some_and(|field| !field.is_object());
            usize::from(own) + fields.values().map(count).sum::<usize>()
        }
        Value::Array(items) => items.iter().map(count).sum(),
        _ => 0,
    }
}

fn is_token(name: &str) -> bool {
    let allowed = |c: char| c.is_ascii_alphanumeric() || IN_A_TOKEN.contains(c);
    !name.is_empty() && name.chars().all(allowed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn field(kind: &str, header: &str) -> Value {
        json!({ "type": kind, "x-mcp-header": header })
    }

    #[test]
    fn marked_inputs_are_repeated_in_headers() {
        let schema = json!({ "properties": {
            "region": field("string", "Region"),
            "where": { "type": "object", "properties": { "shard": field("integer", "Shard") } },
            "dry": field("boolean", "Dry"),
            "query": { "type": "string" },
        } });
        let found = find(&schema).unwrap();
        assert_eq!(found.len(), 3);
        let input = json!({ "region": "măi", "where": { "shard": -7 }, "dry": null });
        let mut sent: Vec<_> = found.iter().filter_map(|field| field.of(&input)).collect();
        sent.sort();
        let sent: Vec<_> = sent.iter().map(|(n, v)| (n.as_str(), v.as_str())).collect();
        assert_eq!(
            sent,
            [
                ("Mcp-Param-Region", "=?base64?bcSDaQ==?="),
                ("Mcp-Param-Shard", "-7"),
            ]
        );
    }

    #[test]
    fn a_tool_that_marks_them_wrong_is_left_out() {
        for wrong in [
            json!({ "a": field("number", "A") }),
            json!({ "a": field("string", "") }),
            json!({ "a": field("string", "two words") }),
            json!({ "a": field("string", "Same"), "b": field("string", "same") }),
            json!({ "a": { "type": "array", "items": field("string", "A") } }),
            json!({ "a": { "anyOf": [field("string", "A")] } }),
        ] {
            assert_eq!(find(&json!({ "properties": wrong })), None, "{wrong}");
        }
        assert_eq!(find(&Value::Null), Some(Vec::new()));
    }
}
