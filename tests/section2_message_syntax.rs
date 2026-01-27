use iacp_core::{validate, Field, MessageInput, OpaqueValue};

fn msg(fields: Vec<Field>) -> MessageInput {
    MessageInput { fields }
}

fn f(name: &str, value: OpaqueValue) -> Field {
    Field {
        name: name.to_string(),
        value,
    }
}

#[test]
fn valid_minimal_structure_version_string() {
    let input = msg(vec![f("structure_version", OpaqueValue::String("x".into()))]);
    assert!(validate(input).is_ok());
}

#[test]
fn invalid_missing_structure_version() {
    let input = msg(vec![f("any", OpaqueValue::Opaque)]);
    assert!(validate(input).is_err());
}

#[test]
fn invalid_structure_version_not_string() {
    let input = msg(vec![f("structure_version", OpaqueValue::Opaque)]);
    assert!(validate(input).is_err());
}

#[test]
fn valid_with_additional_fields_any_names_any_values() {
    let input = msg(vec![
        f("structure_version", OpaqueValue::String("x".into())),
        f("foo", OpaqueValue::Opaque),
        f("", OpaqueValue::Opaque),
        f("bar", OpaqueValue::String("y".into())),
    ]);
    assert!(validate(input).is_ok());
}

#[test]
fn valid_structure_version_present_among_many() {
    let input = msg(vec![
        f("a", OpaqueValue::Opaque),
        f("b", OpaqueValue::Opaque),
        f("structure_version", OpaqueValue::String("x".into())),
        f("c", OpaqueValue::Opaque),
    ]);
    assert!(validate(input).is_ok());
}

#[test]
fn valid_with_duplicate_structure_version_one_string_one_not_string() {
    let input = msg(vec![
        f("structure_version", OpaqueValue::Opaque),
        f("structure_version", OpaqueValue::String("x".into())),
    ]);
    assert!(validate(input).is_ok());
}

#[test]
fn invalid_with_duplicate_structure_version_none_string() {
    let input = msg(vec![
        f("structure_version", OpaqueValue::Opaque),
        f("structure_version", OpaqueValue::Opaque),
    ]);
    assert!(validate(input).is_err());
}

#[test]
fn determinism_same_input_same_output_class() {
    let input1 = msg(vec![
        f("structure_version", OpaqueValue::String("x".into())),
        f("foo", OpaqueValue::Opaque),
    ]);
    let input2 = input1.clone();
    assert_eq!(validate(input1).is_ok(), validate(input2).is_ok());
}
