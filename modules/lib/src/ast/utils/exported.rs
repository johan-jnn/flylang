use crate::{ast::definables::Definable, ast::utils::localizable::ModuleLocalized};

pub struct Exported {
    value: Box<ModuleLocalized<Definable>>,
    named: ModuleLocalized<String>,
}
