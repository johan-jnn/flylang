use crate::flylang::ast::literals::{number::Number, string::String, word::Word};

pub mod number;
pub mod string;
pub mod word;

pub enum Literal {
    String(Box<String>),
    Number(Box<Number>),
    Word(Box<Word>),
}
