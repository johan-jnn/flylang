use crate::ast::{
    expressions::Expression, modules::localizable::ModuleLocalized, statements::Statement,
};

pub struct Loop {
    pub initializer: ModuleLocalized<Expression>,
    pub incrementor: ModuleLocalized<Expression>,
    pub breaker: ModuleLocalized<Expression>,

    pub body: Vec<ModuleLocalized<Statement>>,
}
