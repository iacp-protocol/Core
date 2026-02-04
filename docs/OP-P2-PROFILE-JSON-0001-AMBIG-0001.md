[1mdiff --git a/Cargo.lock b/Cargo.lock[m
[1mindex 8473035..c65150a 100644[m
[1m--- a/Cargo.lock[m
[1m+++ b/Cargo.lock[m
[36m@@ -5,3 +5,101 @@[m [mversion = 4[m
 [[package]][m
 name = "iacp_core"[m
 version = "0.1.0"[m
[32m+[m[32mdependencies = [[m
[32m+[m[32m "serde_json",[m
[32m+[m[32m][m
[32m+[m
[32m+[m[32m[[package]][m
[32m+[m[32mname = "itoa"[m
[32m+[m[32mversion = "1.0.17"[m
[32m+[m[32msource = "registry+https://github.com/rust-lang/crates.io-index"[m
[32m+[m[32mchecksum = "92ecc6618181def0457392ccd0ee51198e065e016d1d527a7ac1b6dc7c1f09d2"[m
[32m+[m
[32m+[m[32m[[package]][m
[32m+[m[32mname = "memchr"[m
[32m+[m[32mversion = "2.7.6"[m
[32m+[m[32msource = "registry+https://github.com/rust-lang/crates.io-index"[m
[32m+[m[32mchecksum = "f52b00d39961fc5b2736ea853c9cc86238e165017a493d1d5c8eac6bdc4cc273"[m
[32m+[m
[32m+[m[32m[[package]][m
[32m+[m[32mname = "proc-macro2"[m
[32m+[m[32mversion = "1.0.106"[m
[32m+[m[32msource = "registry+https://github.com/rust-lang/crates.io-index"[m
[32m+[m[32mchecksum = "8fd00f0bb2e90d81d1044c2b32617f68fcb9fa3bb7640c23e9c748e53fb30934"[m
[32m+[m[32mdependencies = [[m
[32m+[m[32m "unicode-ident",[m
[32m+[m[32m][m
[32m+[m
[32m+[m[32m[[package]][m
[32m+[m[32mname = "quote"[m
[32m+[m[32mversion = "1.0.44"[m
[32m+[m[32msource = "registry+https://github.com/rust-lang/crates.io-index"[m
[32m+[m[32mchecksum = "21b2ebcf727b7760c461f091f9f0f539b77b8e87f2fd88131e7f1b433b3cece4"[m
[32m+[m[32mdependencies = [[m
[32m+[m[32m "proc-macro2",[m
[32m+[m[32m][m
[32m+[m
[32m+[m[32m[[package]][m
[32m+[m[32mname = "serde"[m
[32m+[m[32mversion = "1.0.228"[m
[32m+[m[32msource = "registry+https://github.com/rust-lang/crates.io-index"[m
[32m+[m[32mchecksum = "9a8e94ea7f378bd32cbbd37198a4a91436180c5bb472411e48b5ec2e2124ae9e"[m
[32m+[m[32mdependencies = [[m
[32m+[m[32m "serde_core",[m
[32m+[m[32m][m
[32m+[m
[32m+[m[32m[[package]][m
[32m+[m[32mname = "serde_core"[m
[32m+[m[32mversion = "1.0.228"[m
[32m+[m[32msource = "registry+https://github.com/rust-lang/crates.io-index"[m
[32m+[m[32mchecksum = "41d385c7d4ca58e59fc732af25c3983b67ac852c1a25000afe1175de458b67ad"[m
[32m+[m[32mdependencies = [[m
[32m+[m[32m "serde_derive",[m
[32m+[m[32m][m
[32m+[m
[32m+[m[32m[[package]][m
[32m+[m[32mname = "serde_derive"[m
[32m+[m[32mversion = "1.0.228"[m
[32m+[m[32msource = "registry+https://github.com/rust-lang/crates.io-index"[m
[32m+[m[32mchecksum = "d540f220d3187173da220f885ab66608367b6574e925011a9353e4badda91d79"[m
[32m+[m[32mdependencies = [[m
[32m+[m[32m "proc-macro2",[m
[32m+[m[32m "quote",[m
[32m+[m[32m "syn",[m
[32m+[m[32m][m
[32m+[m
[32m+[m[32m[[package]][m
[32m+[m[32mname = "serde_json"[m
[32m+[m[32mversion = "1.0.149"[m
[32m+[m[32msource = "registry+https://github.com/rust-lang/crates.io-index"[m
[32m+[m[32mchecksum = "83fc039473c5595ace860d8c4fafa220ff474b3fc6bfdb4293327f1a37e94d86"[m
[32m+[m[32mdependencies = [[m
[32m+[m[32m "itoa",[m
[32m+[m[32m "memchr",[m
[32m+[m[32m "serde",[m
[32m+[m[32m "serde_core",[m
[32m+[m[32m "zmij",[m
[32m+[m[32m][m
[32m+[m
[32m+[m[32m[[package]][m
[32m+[m[32mname = "syn"[m
[32m+[m[32mversion = "2.0.114"[m
[32m+[m[32msource = "registry+https://github.com/rust-lang/crates.io-index"[m
[32m+[m[32mchecksum = "d4d107df263a3013ef9b1879b0df87d706ff80f65a86ea879bd9c31f9b307c2a"[m
[32m+[m[32mdependencies = [[m
[32m+[m[32m "proc-macro2",[m
[32m+[m[32m "quote",[m
[32m+[m[32m "unicode-ident",[m
[32m+[m[32m][m
[32m+[m
[32m+[m[32m[[package]][m
[32m+[m[32mname = "unicode-ident"[m
[32m+[m[32mversion = "1.0.22"[m
[32m+[m[32msource = "registry+https://github.com/rust-lang/crates.io-index"[m
[32m+[m[32mchecksum = "9312f7c4f6ff9069b165498234ce8be658059c6728633667c526e27dc2cf1df5"[m
[32m+[m
[32m+[m[32m[[package]][m
[32m+[m[32mname = "zmij"[m
[32m+[m[32mversion = "1.0.17"[m
[32m+[m[32msource = "registry+https://github.com/rust-lang/crates.io-index"[m
[32m+[m[32mchecksum = "02aae0f83f69aafc94776e879363e9771d7ecbffe2c7fbb6c14c5e00dfe88439"[m
[1mdiff --git a/Cargo.toml b/Cargo.toml[m
[1mindex 4bca1e4..d9961f4 100644[m
[1m--- a/Cargo.toml[m
[1m+++ b/Cargo.toml[m
[36m@@ -4,3 +4,6 @@[m [mversion = "0.1.0"[m
 edition = "2021"[m
 [m
 [dependencies][m
[32m+[m[32mserde_json = "1"[m
[41m+[m
[41m+[m
[1mdiff --git a/src/lib.rs b/src/lib.rs[m
[1mindex 4eba469..7df218a 100644[m
[1m--- a/src/lib.rs[m
[1m+++ b/src/lib.rs[m
[36m@@ -5,3 +5,4 @@[m [mpub mod validate;[m
 pub use error::SignalE;[m
 pub use model::{Field, MessageInput, OpaqueValue, ParsedMessage};[m
 pub use validate::validate;[m
[32m+[m[32mpub mod profiles;[m
[1mdiff --git a/src/profiles/mod.rs b/src/profiles/mod.rs[m
[1mnew file mode 100644[m
[1mindex 0000000..375a824[m
[1m--- /dev/null[m
[1m+++ b/src/profiles/mod.rs[m
[36m@@ -0,0 +1 @@[m
[32m+[m[32mpub mod profile_json_0001;[m
[1mdiff --git a/src/profiles/profile_json_0001.rs b/src/profiles/profile_json_0001.rs[m
[1mnew file mode 100644[m
[1mindex 0000000..bde6aa7[m
[1m--- /dev/null[m
[1m+++ b/src/profiles/profile_json_0001.rs[m
[36m@@ -0,0 +1,67 @@[m
[32m+[m[32muse serde_json::Value;[m
[32m+[m
[32m+[m[32muse crate::model::{Field, MessageInput, OpaqueValue};[m
[32m+[m[32muse crate::error::SignalE;[m
[32m+[m
[32m+[m[32m/// Decoding yields:[m
[32m+[m[32m/// - a JSON object representation, or[m
[32m+[m[32m/// - a JSON parsing failure.[m
[32m+[m[32m///[m
[32m+[m[32m/// This module performs no validation beyond JSON well-formedness and[m
[32m+[m[32m/// the mechanical mappings described by PROFILE-JSON-0001.[m
[32m+[m[32m#[derive(Debug, Clone, PartialEq)][m
[32m+[m[32mpub struct JsonObjectRep {[m
[32m+[m[32m    pub object: serde_json::Map<String, Value>,[m
[32m+[m[32m}[m
[32m+[m
[32m+[m[32mpub fn decode_json(input: &str) -> Result<JsonObjectRep, SignalE> {[m
[32m+[m[32m    let v: Value = serde_json::from_str(input).map_err(|_| SignalE)?;[m
[32m+[m
[32m+[m[32m    match v {[m
[32m+[m[32m        Value::Object(object) => Ok(JsonObjectRep { object }),[m
[32m+[m[32m        _ => Err(SignalE),[m
[32m+[m[32m    }[m
[32m+[m[32m}[m
[32m+[m
[32m+[m[32m/// Mechanical mapping described by PROFILE-JSON-0001:[m
[32m+[m[32m/// Core field `structure_version` <-> JSON member "structure_version" as a JSON string.[m
[32m+[m[32m/// No other mappings are described.[m
[32m+[m[32mpub fn decode_to_message_input(input: &str) -> Result<MessageInput, SignalE> {[m
[32m+[m[32m    let rep = decode_json(input)?;[m
[32m+[m
[32m+[m[32m    let mut fields: Vec<Field> = Vec::new();[m
[32m+[m
[32m+[m[32m    if let Some(Value::String(sv)) = rep.object.get("structure_version") {[m
[32m+[m[32m        fields.push(Field {[m
[32m+[m[32m            name: "structure_version".to_string(),[m
[32m+[m[32m            value: OpaqueValue::String(sv.clone()),[m
[32m+[m[32m        });[m
[32m+[m[32m    }[m
[32m+[m
[32m+[m[32m    Ok(MessageInput { fields })[m
[32m+[m[32m}[m
[32m+[m
[32m+[m[32m/// Encoding described by PROFILE-JSON-0001:[m
[32m+[m[32m/// If a `structure_version` field exists with a string value, it is mapped to a JSON member[m
[32m+[m[32m/// named "structure_version" with a JSON string value.[m
[32m+[m[32m/// No other mappings are described.[m
[32m+[m[32mpub fn encode_from_message_input(msg: &MessageInput) -> JsonObjectRep {[m
[32m+[m[32m    let mut object = serde_json::Map::<String, Value>::new();[m
[32m+[m
[32m+[m[32m    // Mechanical: scan fields, and when a structure_version string is encountered,[m
[32m+[m[32m    // the JSON member is set to that string.[m
[32m+[m[32m    for f in &msg.fields {[m
[32m+[m[32m        if f.name == "structure_version" {[m
[32m+[m[32m            if let OpaqueValue::String(s) = &f.value {[m
[32m+[m[32m                object.insert("structure_version".to_string(), Value::String(s.clone()));[m
[32m+[m[32m            }[m
[32m+[m[32m        }[m
[32m+[m[32m    }[m
[32m+[m
[32m+[m[32m    JsonObjectRep { object }[m
[32m+[m[32m}[m
[32m+[m
[32m+[m[32mpub fn encode_json_string(msg: &MessageInput) -> String {[m
[32m+[m[32m    let rep = encode_from_message_input(msg);[m
[32m+[m[32m    Value::Object(rep.object).to_string()[m
[32m+[m[32m}[m
[1mdiff --git a/tests/profile_json_0001.rs b/tests/profile_json_0001.rs[m
[1mnew file mode 100644[m
[1mindex 0000000..44353c2[m
[1m--- /dev/null[m
[1m+++ b/tests/profile_json_0001.rs[m
[36m@@ -0,0 +1,58 @@[m
[32m+[m[32muse iacp_core::model::{Field, MessageInput, OpaqueValue};[m
[32m+[m[32muse iacp_core::profiles::profile_json_0001::*;[m
[32m+[m
[32m+[m[32m#[test][m
[32m+[m[32mfn decode_valid_object_yields_rep() {[m
[32m+[m[32m    let rep = decode_json(r#"{"structure_version":"x"}"#).unwrap();[m
[32m+[m[32m    assert!(rep.object.contains_key("structure_version"));[m
[32m+[m[32m}[m
[32m+[m
[32m+[m[32m#[test][m
[32m+[m[32mfn decode_invalid_json_yields_signal_e() {[m
[32m+[m[32m    let r = decode_json(r#"{"structure_version":"x""#);[m
[32m+[m[32m    assert!(r.is_err());[m
[32m+[m[32m}[m
[32m+[m
[32m+[m[32m#[test][m
[32m+[m[32mfn decode_non_object_yields_signal_e() {[m
[32m+[m[32m    let r = decode_json(r#""not an object""#);[m
[32m+[m[32m    assert!(r.is_err());[m
[32m+[m[32m}[m
[32m+[m
[32m+[m[32m#[test][m
[32m+[m[32mfn decode_maps_structure_version_only_when_string() {[m
[32m+[m[32m    let msg = decode_to_message_input(r#"{"structure_version":"v0"}"#).unwrap();[m
[32m+[m[32m    assert_eq!(msg.fields.len(), 1);[m
[32m+[m[32m    assert_eq!(msg.fields[0].name, "structure_version");[m
[32m+[m[32m    assert!(matches!(msg.fields[0].value, OpaqueValue::String(_)));[m
[32m+[m[32m}[m
[32m+[m
[32m+[m[32m#[test][m
[32m+[m[32mfn decode_ignores_non_string_structure_version() {[m
[32m+[m[32m    let msg = decode_to_message_input(r#"{"structure_version":123,"x":true}"#).unwrap();[m
[32m+[m[32m    assert_eq!(msg.fields.len(), 0);[m
[32m+[m[32m}[m
[32m+[m
[32m+[m[32m#[test][m
[32m+[m[32mfn encode_sets_structure_version_member_if_present_as_string() {[m
[32m+[m[32m    let msg = MessageInput {[m
[32m+[m[32m        fields: vec![[m
[32m+[m[32m            Field { name: "a".to_string(), value: OpaqueValue::Opaque },[m
[32m+[m[32m            Field { name: "structure_version".to_string(), value: OpaqueValue::String("v0".to_string()) },[m
[32m+[m[32m        ],[m
[32m+[m[32m    };[m
[32m+[m[32m    let s = encode_json_string(&msg);[m
[32m+[m[32m    assert!(s.contains(r#""structure_version":"v0""#));[m
[32m+[m[32m}[m
[32m+[m
[32m+[m[32m#[test][m
[32m+[m[32mfn determinism_same_input_same_output() {[m
[32m+[m[32m    let msg = MessageInput {[m
[32m+[m[32m        fields: vec![[m
[32m+[m[32m            Field { name: "structure_version".to_string(), value: OpaqueValue::String("v0".to_string()) },[m
[32m+[m[32m        ],[m
[32m+[m[32m    };[m
[32m+[m[32m    let a = encode_json_string(&msg);[m
[32m+[m[32m    let b = encode_json_string(&msg);[m
[32m+[m[32m    assert_eq!(a, b);[m
[32m+[m[32m}[m
