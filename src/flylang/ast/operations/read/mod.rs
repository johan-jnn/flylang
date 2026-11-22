use crate::flylang::ast::{
    expressions::Expression,
    utils::localizable::{ModuleLocalized, ModuleLocation},
};

pub struct Read {
    pub owner: ModuleLocalized<Expression>,
    pub read: ModuleLocalized<Expression>,

    pub loc: ModuleLocation,
}
