use crate::error::SignalE;
use crate::model::{MessageInput, OpaqueValue, ParsedMessage};

pub fn validate(input: MessageInput) -> Result<ParsedMessage, SignalE> {
    let has_required = input.fields.iter().any(|f| {
        f.name == "structure_version" && matches!(f.value, OpaqueValue::String(_))
    });

    if has_required {
        Ok(ParsedMessage { fields: input.fields })
    } else {
        Err(SignalE)
    }
}
