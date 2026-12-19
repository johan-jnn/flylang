use crate::ast::expressions::Expression;
use crate::ast::interfaces::node::LangAstNode;

#[derive(Debug, Clone)]
pub struct Read {
    pub owner: Expression,
    pub read: Expression,
}

impl LangAstNode<'_> for Read {}
