use crate::ast::interfaces::node::LangAstNode;
use crate::ast::{
    expressions::Expression, modules::localizable::ModuleLocalized,
    operations::test::operations::TestOperations,
};

pub mod operations;

#[derive(Debug, Clone)]
pub struct Test {
    pub operands: [ModuleLocalized<Expression>; 2],
    pub operation: ModuleLocalized<TestOperations>,
}

impl LangAstNode for Test {}
