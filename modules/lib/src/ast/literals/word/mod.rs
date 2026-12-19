use crate::ast::interfaces::node::LangAstNode;
use crate::ast::modules::localizable::ModuleLocalized;

#[derive(Debug, Clone)]
pub struct Word {
    pub name: ModuleLocalized<String>,
}

impl LangAstNode for Word {}
