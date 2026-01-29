use iacp_core::model::{Field, MessageInput, OpaqueValue};
use iacp_core::profiles::profile_json_0001::*;

#[test]
fn decode_valid_object_yields_rep() {
    let rep = decode_json(r#"{"structure_version":"x"}"#).unwrap();
    assert!(rep.object.contains_key("structure_version"));
}

#[test]
fn decode_invalid_json_yields_signal_e() {
    let r = decode_json(r#"{"structure_version":"x""#);
    assert!(r.is_err());
}

#[test]
fn decode_non_object_yields_signal_e() {
    let r = decode_json(r#""not an object""#);
    assert!(r.is_err());
}

#[test]
fn decode_maps_structure_version_only_when_string() {
    let msg = decode_to_message_input(r#"{"structure_version":"v0"}"#).unwrap();
    assert_eq!(msg.fields.len(), 1);
    assert_eq!(msg.fields[0].name, "structure_version");
    assert!(matches!(msg.fields[0].value, OpaqueValue::String(_)));
}

#[test]
fn decode_ignores_non_string_structure_version() {
    let msg = decode_to_message_input(r#"{"structure_version":123,"x":true}"#).unwrap();
    assert_eq!(msg.fields.len(), 0);
}

#[test]
fn encode_sets_structure_version_member_if_present_as_string() {
    let msg = MessageInput {
        fields: vec![
            Field { name: "a".to_string(), value: OpaqueValue::Opaque },
            Field { name: "structure_version".to_string(), value: OpaqueValue::String("v0".to_string()) },
        ],
    };
    let s = encode_json_string(&msg);
    assert!(s.contains(r#""structure_version":"v0""#));
}

#[test]
fn determinism_same_input_same_output() {
    let msg = MessageInput {
        fields: vec![
            Field { name: "structure_version".to_string(), value: OpaqueValue::String("v0".to_string()) },
        ],
    };
    let a = encode_json_string(&msg);
    let b = encode_json_string(&msg);
    assert_eq!(a, b);
}
