use crate::ast::interfaces::node::LangAstNode;
use crate::ast::{definables::Definable, literals::Literal, operations::Operation};

#[derive(Debug, Clone)]
pub enum Expression {
    Operation(Box<Operation>),
    Definition(Box<Definable>),
    Literal(Box<Literal>),
}

impl LangAstNode<'_> for Expression {}
