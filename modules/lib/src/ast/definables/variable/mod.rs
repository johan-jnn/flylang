use crate::ast::{
    expressions::Expression,
    modules::localizable::{ModuleLocalized, ModuleLocation},
};

pub struct Variable {
    pub name: ModuleLocalized<String>,
    pub value: ModuleLocalized<Expression>,
    pub is_constant: bool,

    pub loc: ModuleLocation,
}
