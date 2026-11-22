use crate::flylang::ast::{definables::Definable, literals::Literal, operations::Operation};

pub enum Expression {
    Operation(Box<Operation>),
    Definition(Box<Definable>),
    Literal(Box<Literal>),
}
