use crate::ast::{expressions::Expression, modules::localizable::ModuleLocalized};

pub struct TernaryTest {
    pub test: ModuleLocalized<Expression>,
    pub positive: ModuleLocalized<Expression>,
    pub negative: ModuleLocalized<Expression>,
}
