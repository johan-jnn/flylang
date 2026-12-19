use crate::ast::{definables::Definable, modules::localizable::ModuleLocalized};

pub struct Exported {
    value: Box<ModuleLocalized<Definable>>,
    named: ModuleLocalized<String>,
}
