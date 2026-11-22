use crate::flylang::ast::{
    definables::{class::visibility_modifier::Visibility, function::Function, variable::Variable},
    utils::localizable::{ModuleLocalized, ModuleLocation},
};

pub mod visibility_modifier;

pub struct Class {
    pub name: Option<ModuleLocalized<String>>,
    pub attributes: Vec<ModuleLocalized<Visibility<Variable>>>,
    pub methods: Vec<ModuleLocalized<Visibility<Function>>>,
    pub constructor: ModuleLocalized<Function>,

    pub loc: ModuleLocation,
}
