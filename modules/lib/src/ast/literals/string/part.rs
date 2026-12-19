use crate::ast::expressions::Expression;
use crate::ast::interfaces::node::LangAstNode;

#[derive(Debug, Clone)]
pub enum StringPart {
    Raw(),
    Expression(Expression),
}

impl LangAstNode<'_> for StringPart {}
