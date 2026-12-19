use crate::ast::interfaces::node::LangAstNode;
use crate::ast::{
    definables::{class::visibility_modifier::Visibility, function::Function, variable::Variable},
    modules::localizable::{ModuleLocalized, ModuleLocation},
};

pub mod visibility_modifier;

#[derive(Debug, Clone)]
pub struct Class {
    pub name: Option<ModuleLocalized<String>>,
    pub attributes: Vec<ModuleLocalized<Visibility<Variable>>>,
    pub methods: Vec<ModuleLocalized<Visibility<Function>>>,
    pub constructor: ModuleLocalized<Function>,

    pub loc: ModuleLocation,
}

impl LangAstNode for Class {}
