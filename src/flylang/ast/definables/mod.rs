use crate::flylang::ast::definables::{class::Class, function::Function, variable::Variable};

pub mod class;
pub mod function;
pub mod variable;

pub enum Definable {
    Function(Box<Function>),
    Variable(Box<Variable>),
    Class(Class),
}
