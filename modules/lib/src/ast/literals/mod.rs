use crate::ast::interfaces::node::LangAstNode;
use crate::ast::literals::{number::Number, string::String, word::Word};

pub mod number;
pub mod string;
pub mod word;

#[derive(Debug, Clone)]
pub enum Literal {
    String(Box<String>),
    Number(Box<Number>),
    Word(Box<Word>),
}

impl LangAstNode<'_> for Literal {}
