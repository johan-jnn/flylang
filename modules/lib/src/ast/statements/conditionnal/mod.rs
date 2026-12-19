use crate::ast::interfaces::node::LangAstNode;
use crate::ast::{
    expressions::Expression,
    modules::localizable::{ModuleLocalized, ModuleLocation},
    statements::Statement,
};

#[derive(Debug, Clone)]
pub struct Conditionnal {
    pub test: ModuleLocalized<Expression>,

    pub positive: Vec<ModuleLocalized<Statement>>,
    pub negative: Vec<ModuleLocalized<Statement>>,

    pub loc: ModuleLocation,
}

impl LangAstNode for Conditionnal {}
