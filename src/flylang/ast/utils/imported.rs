use crate::flylang::ast::{
    Module,
    utils::{exported::Exported, localizable::ModuleLocalized},
};

pub struct Imported {
    module: Box<ModuleLocalized<Module>>,
    imported: Vec<ModuleLocalized<Exported>>,
    wrapper_variable: Option<ModuleLocalized<String>>,
}
