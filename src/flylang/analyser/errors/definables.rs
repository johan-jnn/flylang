use crate::flylang::{
    errors::{ErrorType, RaisableErr},
    parser::ast::{Node, definables::Definable},
};

pub struct AlreadyDefined {
    pub defined_node: Node<Definable>,
    pub defining_node: Node<Definable>,
}
impl RaisableErr for AlreadyDefined {
    fn _code(&self) -> i32 {
        1
    }
    fn _kind(&self) -> crate::flylang::errors::ErrorType {
        ErrorType::Stop
    }
}
