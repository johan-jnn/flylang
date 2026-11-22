use crate::flylang::ast::{
    expressions::Expression,
    statements::{conditionnal::Conditionnal, loops::Loop},
};

pub mod conditionnal;
pub mod loops;

pub enum Statement {
    ResultOf(Box<Expression>),

    Conditionnal(Box<Conditionnal>),
    Loop(Loop),
}
