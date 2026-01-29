use serde_json::Value;

use crate::model::{Field, MessageInput, OpaqueValue};
use crate::error::SignalE;

/// Decoding yields:
/// - a JSON object representation, or
/// - a JSON parsing failure.
///
/// This module performs no validation beyond JSON well-formedness and
/// the mechanical mappings described by PROFILE-JSON-0001.
#[derive(Debug, Clone, PartialEq)]
pub struct JsonObjectRep {
    pub object: serde_json::Map<String, Value>,
}

pub fn decode_json(input: &str) -> Result<JsonObjectRep, SignalE> {
    let v: Value = serde_json::from_str(input).map_err(|_| SignalE)?;

    match v {
        Value::Object(object) => Ok(JsonObjectRep { object }),
        _ => Err(SignalE),
    }
}

/// Mechanical mapping described by PROFILE-JSON-0001:
/// Core field `structure_version` <-> JSON member "structure_version" as a JSON string.
/// No other mappings are described.
pub fn decode_to_message_input(input: &str) -> Result<MessageInput, SignalE> {
    let rep = decode_json(input)?;

    let mut fields: Vec<Field> = Vec::new();

    if let Some(Value::String(sv)) = rep.object.get("structure_version") {
        fields.push(Field {
            name: "structure_version".to_string(),
            value: OpaqueValue::String(sv.clone()),
        });
    }

    Ok(MessageInput { fields })
}

/// Encoding described by PROFILE-JSON-0001:
/// If a `structure_version` field exists with a string value, it is mapped to a JSON member
/// named "structure_version" with a JSON string value.
/// No other mappings are described.
pub fn encode_from_message_input(msg: &MessageInput) -> JsonObjectRep {
    let mut object = serde_json::Map::<String, Value>::new();

    // Mechanical: scan fields, and when a structure_version string is encountered,
    // the JSON member is set to that string.
    for f in &msg.fields {
        if f.name == "structure_version" {
            if let OpaqueValue::String(s) = &f.value {
                object.insert("structure_version".to_string(), Value::String(s.clone()));
            }
        }
    }

    JsonObjectRep { object }
}

pub fn encode_json_string(msg: &MessageInput) -> String {
    let rep = encode_from_message_input(msg);
    Value::Object(rep.object).to_string()
}
