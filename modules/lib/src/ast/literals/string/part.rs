use crate::ast::interfaces::node::LangAstNode;
use crate::ast::{
    expressions::Expression,
    modules::localizable::{ModuleLocalized, ModuleLocation},
};

#[derive(Debug, Clone)]
pub enum StringPart {
    Raw(ModuleLocation),
    Expression(ModuleLocalized<Expression>),
}

impl LangAstNode for StringPart {}
