#[derive(Clone, Debug, PartialEq)]
pub enum OpaqueValue {
    String(String),
    Opaque,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Field {
    pub name: String,
    pub value: OpaqueValue,
}

/// Entrée Core : collection de champs (ordre préservé, doublons possibles).
#[derive(Clone, Debug, PartialEq)]
pub struct MessageInput {
    pub fields: Vec<Field>,
}

/// Sortie positive : structure Message parsée (sans interprétation).
#[derive(Clone, Debug, PartialEq)]
pub struct ParsedMessage {
    pub fields: Vec<Field>,
}
