use crate::ast::{
    expressions::Expression,
    modules::localizable::{ModuleLocalized, ModuleLocation},
};

pub enum StringPart {
    Raw(ModuleLocation),
    Expression(ModuleLocalized<Expression>),
}
