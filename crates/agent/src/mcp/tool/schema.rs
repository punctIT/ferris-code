use serde_json::{Value, json};

use crate::mcp::tool::mirrored_headers;

const NOT_FOR_MODELS: [&str; 3] = ["$schema", "$id", mirrored_headers::FIELD];
const NOT_AT_THE_TOP: [&str; 3] = ["oneOf", "anyOf", "allOf"];

pub fn clean(schema: &Value) -> Value {
    let mut schema = schema.clone();
    if !schema.is_object() {
        schema = json!({});
    }
    without(&mut schema);
    if let Some(top) = schema.as_object_mut() {
        for name in NOT_AT_THE_TOP {
            top.remove(name);
        }
        top.insert("type".into(), "object".into());
        if !top.get("properties").is_some_and(Value::is_object) {
            top.insert("properties".into(), json!({}));
        }
    }
    schema
}

fn without(schema: &mut Value) {
    match schema {
        Value::Object(fields) => {
            for name in NOT_FOR_MODELS {
                if fields.get(name).is_some_and(Value::is_string) {
                    fields.remove(name);
                }
            }
            fields.values_mut().for_each(without);
        }
        Value::Array(items) => items.iter_mut().for_each(without),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_schema_fits_every_provider() {
        let given = json!({
            "$schema": "https://json-schema.org/draft/2020-12/schema",
            "anyOf": [{ "required": ["a"] }],
            "properties": {
                "a": { "type": "string", "x-mcp-header": "A" },
                "$id": { "type": "string" },
                "b": { "anyOf": [{ "type": "string" }, { "type": "null" }] },
            },
        });
        let expected = json!({
            "type": "object",
            "properties": {
                "a": { "type": "string" },
                "$id": { "type": "string" },
                "b": { "anyOf": [{ "type": "string" }, { "type": "null" }] },
            },
        });
        assert_eq!(clean(&given), expected);
        let empty = json!({ "type": "object", "properties": {} });
        assert_eq!(clean(&Value::Null), empty);
    }
}
