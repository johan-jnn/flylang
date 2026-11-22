use crate::flylang::ast::{
    expressions::Expression,
    utils::localizable::{ModuleLocalized, ModuleLocation},
};

pub enum StringPart {
    Raw(ModuleLocation),
    Expression(ModuleLocalized<Expression>),
}
