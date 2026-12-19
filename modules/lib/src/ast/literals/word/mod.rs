use crate::ast::interfaces::node::LangAstNode;

#[derive(Debug, Clone)]
pub struct Word {
    pub name: String,
}

impl LangAstNode<'_> for Word {}
