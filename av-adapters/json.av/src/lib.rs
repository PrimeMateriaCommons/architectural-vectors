//! High-performance JSON parser and validator for PrismΞX.

#[derive(Debug, Clone, PartialEq)]
pub enum JsonValue {
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Array(Vec<JsonValue>),
    Object(std::collections::HashMap<String, JsonValue>),
}

pub fn validate_json_payload(raw: &str) -> Result<JsonValue, String> {
    let parsed: serde_json::Value = serde_json::from_str(raw)
        .map_err(|e| format!("JSON parsing error: {}", e))?;
    Ok(convert_json(parsed))
}

fn convert_json(val: serde_json::Value) -> JsonValue {
    match val {
        serde_json::Value::Null => JsonValue::Null,
        serde_json::Value::Bool(b) => JsonValue::Bool(b),
        serde_json::Value::Number(n) => JsonValue::Number(n.as_f64().unwrap_or(0.0)),
        serde_json::Value::String(s) => JsonValue::String(s),
        serde_json::Value::Array(arr) => JsonValue::Array(arr.into_iter().map(convert_json).collect()),
        serde_json::Value::Object(obj) => {
            JsonValue::Object(obj.into_iter().map(|(k, v)| (k, convert_json(v))).collect())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_json() {
        let res = validate_json_payload(r#"{"status": "ok", "code": 200}"#);
        assert!(res.is_ok());
    }

    #[test]
    fn test_invalid_json() {
        let res = validate_json_payload(r#"{"status": "ok"#);
        assert!(res.is_err());
    }
}
