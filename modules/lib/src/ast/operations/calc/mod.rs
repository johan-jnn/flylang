use crate::ast::interfaces::node::LangAstNode;
use crate::ast::{
    expressions::Expression, modules::localizable::ModuleLocalized,
    operations::calc::operations::CalcOperations,
};

pub mod operations;

#[derive(Debug, Clone)]
pub struct Calc {
    operands: [ModuleLocalized<Expression>; 2],
    operation: ModuleLocalized<CalcOperations>,
}

impl LangAstNode for Calc {}
