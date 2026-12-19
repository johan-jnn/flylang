use crate::ast::modules::{exported::Exported, localizable::ModuleLocalized, module::Module};

#[derive(Debug, Clone)]
pub struct Imported {
    module: Box<ModuleLocalized<Module>>,
    imported: Vec<ModuleLocalized<Exported>>,
    wrapper_variable: Option<ModuleLocalized<String>>,
}
