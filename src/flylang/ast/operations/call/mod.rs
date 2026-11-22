use crate::flylang::ast::{
    expressions::Expression,
    utils::localizable::{ModuleLocalized, ModuleLocation},
};

pub struct Call {
    pub function: ModuleLocalized<Expression>,
    pub arguments: Vec<ModuleLocalized<Expression>>,

    pub loc: ModuleLocation,
}
