use crate::ast::expressions::Expression;
use crate::ast::interfaces::node::LangAstNode;

mod r#impl;

#[derive(Debug, Clone)]
pub struct Function {
    pub name: Option<String>,
    pub arguments: Vec<String>,
    pub body: Vec<Expression>,
}

impl LangAstNode<'_> for Function {}
