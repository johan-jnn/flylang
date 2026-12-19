use crate::ast::interfaces::node::LangAstNode;
use crate::ast::literals::string::part::StringPart;

pub mod part;

#[derive(Debug, Clone)]
pub struct String {
    pub parts: Vec<StringPart>,
}

impl LangAstNode<'_> for String {}
