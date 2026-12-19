use crate::ast::interfaces::node::LangAstNode;
use crate::ast::{
    expressions::Expression,
    modules::localizable::{ModuleLocalized, ModuleLocation},
};

#[derive(Debug, Clone)]
pub struct Read {
    pub owner: ModuleLocalized<Expression>,
    pub read: ModuleLocalized<Expression>,

    pub loc: ModuleLocation,
}

impl LangAstNode for Read {}
