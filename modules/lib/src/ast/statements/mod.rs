use crate::{
    ast::{
        expressions::Expression,
        statements::{conditionnal::Conditionnal, loops::Loop},
    },
    parser::nodes::interfaces::factory::LangNodeParserFactory,
};

pub mod conditionnal;
pub mod loops;

pub enum Statement {
    ResultOf(Box<Expression>),

    Conditionnal(Box<Conditionnal>),
    Loop(Loop),
}
