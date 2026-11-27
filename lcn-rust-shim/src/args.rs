//! The argument helpers the generated dispatch spells (logos-rust-sdk 102f8677 src/args.rs), for the
//! scalar types the two contracts use (tstr, int), with the same messages and the same error objects.

use serde_json::Value;

fn type_name(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}

fn at(index: usize) -> String {
    format!("arg{}", index)
}

fn mismatch(expected: &str, index: usize, value: &Value) -> String {
    format!("expected {} at {}, got {}", expected, at(index), type_name(value))
}

/// The argument at `index`, or `Null` when absent.
pub fn get(args: &[Value], index: usize) -> &Value {
    args.get(index).unwrap_or(&Value::Null)
}

/// LIDL `int`.
pub fn as_i64(args: &[Value], index: usize) -> Result<i64, String> {
    let v = get(args, index);
    v.as_i64().ok_or_else(|| mismatch("integer", index, v))
}

/// LIDL `tstr`.
pub fn as_string(args: &[Value], index: usize) -> Result<String, String> {
    let v = get(args, index);
    v.as_str()
        .map(|s| s.to_string())
        .ok_or_else(|| mismatch("string", index, v))
}

pub fn invalid_args(origin: &str, expected: usize, got: usize) -> Value {
    serde_json::json!({
        "code": "invalid_args",
        "message": format!("expected {} arguments, got {}", expected, got),
        "origin": origin,
    })
}

pub fn dispatch_failed(origin: &str, message: &str) -> Value {
    serde_json::json!({
        "code": "dispatch_failed",
        "message": message,
        "origin": origin,
    })
}

pub const REJECTION_CODES: [&str; 3] = ["dispatch_failed", "invalid_args", "unknown_method"];

/// A provider's refusal arriving as a call's result (narrow match, as the SDK's).
pub fn as_dispatch_rejection(value: &Value) -> Option<&str> {
    let obj = value.as_object()?;
    if obj.len() != 3 {
        return None;
    }
    let code = obj.get("code")?.as_str()?;
    let message = obj.get("message")?.as_str()?;
    obj.get("origin")?.as_str()?;
    if !REJECTION_CODES.contains(&code) {
        return None;
    }
    Some(message)
}
