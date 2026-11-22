use crate::flylang::ast::{
    expressions::Expression,
    statements::Statement,
    utils::localizable::{ModuleLocalized, ModuleLocation},
};

pub struct Conditionnal {
    pub test: ModuleLocalized<Expression>,

    pub positive: Vec<ModuleLocalized<Statement>>,
    pub negative: Vec<ModuleLocalized<Statement>>,

    pub loc: ModuleLocation,
}
