use crate::flylang::ast::{
    expressions::Expression, statements::Statement, utils::localizable::ModuleLocalized,
};

pub struct Loop {
    pub initializer: ModuleLocalized<Expression>,
    pub incrementor: ModuleLocalized<Expression>,
    pub breaker: ModuleLocalized<Expression>,

    pub body: Vec<ModuleLocalized<Statement>>,
}
