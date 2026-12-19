use crate::ast::{
    expressions::Expression,
    modules::localizable::{ModuleLocalized, ModuleLocation},
    statements::Statement,
};

pub struct Conditionnal {
    pub test: ModuleLocalized<Expression>,

    pub positive: Vec<ModuleLocalized<Statement>>,
    pub negative: Vec<ModuleLocalized<Statement>>,

    pub loc: ModuleLocation,
}
