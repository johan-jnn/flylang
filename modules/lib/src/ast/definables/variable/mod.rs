use crate::ast::interfaces::node::LangAstNode;
use crate::ast::{
    expressions::Expression,
    modules::localizable::{ModuleLocalized, ModuleLocation},
};

#[derive(Debug, Clone)]
pub struct Variable {
    pub name: ModuleLocalized<String>,
    pub value: ModuleLocalized<Expression>,
    pub is_constant: bool,

    pub loc: ModuleLocation,
}

impl LangAstNode for Variable {}
