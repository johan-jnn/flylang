use crate::flylang::ast::{
    expressions::Expression, operations::calc::operations::CalcOperations,
    utils::localizable::ModuleLocalized,
};

pub mod operations;

pub struct Calc {
    operands: [ModuleLocalized<Expression>; 2],
    operation: ModuleLocalized<CalcOperations>,
}
