use crate::ast::expressions::Expression;
use crate::ast::interfaces::node::LangAstNode;

#[derive(Debug, Clone)]
pub struct Variable {
    pub name: String,
    pub value: Expression,
    pub is_constant: bool,
}

impl LangAstNode<'_> for Variable {}
