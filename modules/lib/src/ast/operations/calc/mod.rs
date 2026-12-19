use crate::ast::interfaces::node::LangAstNode;
use crate::ast::{expressions::Expression, operations::calc::operations::CalcOperations};

pub mod operations;

#[derive(Debug, Clone)]
pub struct Calc {
    operands: [Expression; 2],
    operation: CalcOperations,
}

impl LangAstNode<'_> for Calc {}
