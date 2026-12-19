use crate::ast::interfaces::node::LangAstNode;
use crate::ast::{
    expressions::Expression,
    modules::localizable::{ModuleLocalized, ModuleLocation},
};

#[derive(Debug, Clone)]
pub struct Call {
    pub function: ModuleLocalized<Expression>,
    pub arguments: Vec<ModuleLocalized<Expression>>,

    pub loc: ModuleLocation,
}

impl LangAstNode for Call {}
