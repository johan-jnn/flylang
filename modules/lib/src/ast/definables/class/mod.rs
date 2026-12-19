use crate::ast::definables::{
    class::visibility_modifier::Visibility, function::Function, variable::Variable,
};
use crate::ast::interfaces::node::LangAstNode;

pub mod visibility_modifier;

#[derive(Debug, Clone)]
pub struct Class {
    pub name: Option<String>,
    pub attributes: Vec<Visibility<Variable>>,
    pub methods: Vec<Visibility<Function>>,
    pub constructor: Function,
}

impl LangAstNode<'_> for Class {}
