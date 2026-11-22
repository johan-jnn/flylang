use crate::flylang::ast::{
    expressions::Expression,
    utils::localizable::{ModuleLocalized, ModuleLocation},
};

mod r#impl;

pub struct Function {
    pub name: Option<ModuleLocalized<String>>,
    pub arguments: Vec<ModuleLocalized<String>>,
    pub body: Vec<ModuleLocalized<Expression>>,
    pub loc: ModuleLocation,
}
