use crate::flylang::{
    ast::utils::localizable::ModuleLocalized, parser::ast::definables::Definable,
};

pub struct Exported {
    value: Box<ModuleLocalized<Definable>>,
    named: ModuleLocalized<String>,
}
