use crate::ast::interfaces::node::LangAstNode;

#[derive(Debug, Clone)]
pub struct Number {}

impl LangAstNode<'_> for Number {}
