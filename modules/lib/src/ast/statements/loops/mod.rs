use crate::ast::interfaces::node::LangAstNode;
use crate::ast::{expressions::Expression, statements::Statement};

#[derive(Debug, Clone)]
pub struct Loop {
    pub initializer: Expression,
    pub incrementor: Expression,
    pub breaker: Expression,

    pub body: Vec<Statement>,
}

impl LangAstNode<'_> for Loop {}
