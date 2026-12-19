use crate::ast::interfaces::node::LangAstNode;
use crate::ast::{
    expressions::Expression, modules::localizable::ModuleLocalized, statements::Statement,
};

#[derive(Debug, Clone)]
pub struct Loop {
    pub initializer: ModuleLocalized<Expression>,
    pub incrementor: ModuleLocalized<Expression>,
    pub breaker: ModuleLocalized<Expression>,

    pub body: Vec<ModuleLocalized<Statement>>,
}

impl LangAstNode for Loop {}
