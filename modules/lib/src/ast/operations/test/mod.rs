use crate::ast::interfaces::node::LangAstNode;
use crate::ast::{expressions::Expression, operations::test::operations::TestOperations};

pub mod operations;

#[derive(Debug, Clone)]
pub struct Test {
    pub operands: [Expression; 2],
    pub operation: TestOperations,
}

impl LangAstNode<'_> for Test {}
