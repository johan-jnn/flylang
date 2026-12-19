use crate::ast::expressions::Expression;
use crate::ast::interfaces::node::LangAstNode;

#[derive(Debug, Clone)]
pub struct Call {
    pub function: Expression,
    pub arguments: Vec<Expression>,
}

impl LangAstNode<'_> for Call {}
