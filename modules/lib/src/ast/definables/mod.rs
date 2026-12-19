use crate::ast::definables::{class::Class, function::Function, variable::Variable};
use crate::ast::interfaces::node::LangAstNode;

pub mod class;
pub mod function;
pub mod variable;

#[derive(Debug, Clone)]
pub enum Definable {
    Function(Box<Function>),
    Variable(Box<Variable>),
    Class(Class),
}

impl LangAstNode<'_> for Definable {}
