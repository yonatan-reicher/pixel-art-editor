use crate::core::sprite::Rgb;
use std::fmt::{self, Display};

#[derive(
    Clone, Debug, PartialEq, Eq, Hash, derive_more::Display, serde::Serialize, serde::Deserialize,
)]
pub enum ValueType {
    #[display("null")]
    Null,
    #[display("char")]
    Char,
    #[display("rgb")]
    Rgb,
}

#[derive(
    Clone,
    Debug,
    Default,
    PartialEq,
    Eq,
    Hash,
    derive_more::From,
    serde::Serialize,
    serde::Deserialize,
)]
pub enum Value {
    #[default]
    #[from]
    Null,
    #[from]
    Char(char),
    #[from]
    Rgb(Rgb),
}

impl Value {
    pub fn get_type(&self) -> ValueType {
        match self {
            Value::Null => ValueType::Null,
            Value::Char(..) => ValueType::Char,
            Value::Rgb(..) => ValueType::Rgb,
        }
    }
}

impl Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Value::Null => write!(f, "null"),
            Value::Char(c) => write!(f, "'{c}'"),
            Value::Rgb(rgb) => write!(f, "rgb({}, {}, {})", rgb.r, rgb.g, rgb.b),
        }
    }
}
