use crate::ast::{
    expressions::Expression, modules::localizable::ModuleLocalized,
    operations::calc::operations::CalcOperations,
};

pub mod operations;

pub struct Calc {
    operands: [ModuleLocalized<Expression>; 2],
    operation: ModuleLocalized<CalcOperations>,
}
