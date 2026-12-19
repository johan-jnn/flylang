use crate::ast::interfaces::node::LangAstNode;
use crate::ast::{expressions::Expression, modules::localizable::ModuleLocalized};

#[derive(Debug, Clone)]
pub struct TernaryTest {
    pub test: ModuleLocalized<Expression>,
    pub positive: ModuleLocalized<Expression>,
    pub negative: ModuleLocalized<Expression>,
}

impl LangAstNode for TernaryTest {}
