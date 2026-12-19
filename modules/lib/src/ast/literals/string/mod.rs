use crate::ast::interfaces::node::LangAstNode;
use crate::ast::{literals::string::part::StringPart, modules::localizable::ModuleLocation};

pub mod part;

#[derive(Debug, Clone)]
pub struct String {
    pub parts: Vec<StringPart>,
    pub loc: ModuleLocation,
}

impl LangAstNode for String {}
