use crate::ast::interfaces::node::LangAstNode;
use crate::ast::{expressions::Expression, statements::Statement};

#[derive(Debug, Clone)]
pub struct Conditionnal {
    pub test: Expression,

    pub positive: Vec<Statement>,
    pub negative: Vec<Statement>,
}

impl LangAstNode<'_> for Conditionnal {}
