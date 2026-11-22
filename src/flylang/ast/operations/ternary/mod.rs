use crate::flylang::ast::{expressions::Expression, utils::localizable::ModuleLocalized};

pub struct TernaryTest {
    pub test: ModuleLocalized<Expression>,
    pub positive: ModuleLocalized<Expression>,
    pub negative: ModuleLocalized<Expression>,
}
