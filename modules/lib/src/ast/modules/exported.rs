use crate::ast::{definables::Definable, modules::localizable::ModuleLocalized};

#[derive(Debug, Clone)]
pub struct Exported {
    value: Box<ModuleLocalized<Definable>>,
    named: ModuleLocalized<String>,
}
