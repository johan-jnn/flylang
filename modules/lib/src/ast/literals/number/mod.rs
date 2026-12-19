use crate::ast::interfaces::node::LangAstNode;
use crate::ast::modules::localizable::ModuleLocation;

#[derive(Debug, Clone)]
pub struct Number {
    pub loc: ModuleLocation,
}

impl LangAstNode for Number {}
