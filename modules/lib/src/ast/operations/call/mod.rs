use crate::ast::{
    expressions::Expression,
    modules::localizable::{ModuleLocalized, ModuleLocation},
};

pub struct Call {
    pub function: ModuleLocalized<Expression>,
    pub arguments: Vec<ModuleLocalized<Expression>>,

    pub loc: ModuleLocation,
}
