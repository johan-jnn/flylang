use crate::flylang::ast::{
    expressions::Expression, operations::test::operations::TestOperations,
    utils::localizable::ModuleLocalized,
};

pub mod operations;

pub struct Test {
    pub operands: [ModuleLocalized<Expression>; 2],
    pub operation: ModuleLocalized<TestOperations>,
}
