use crate::ast::interfaces::node::LangAstNode;
use crate::ast::{
    expressions::Expression,
    modules::localizable::{ModuleLocalized, ModuleLocation},
};

mod r#impl;

#[derive(Debug, Clone)]
pub struct Function {
    pub name: Option<ModuleLocalized<String>>,
    pub arguments: Vec<ModuleLocalized<String>>,
    pub body: Vec<ModuleLocalized<Expression>>,
    pub loc: ModuleLocation,
}

impl LangAstNode for Function {}
