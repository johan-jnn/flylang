use crate::ast::interfaces::node::LangAstNode;
use crate::{
    ast::{
        expressions::Expression,
        statements::{conditionnal::Conditionnal, loops::Loop},
    },
    parser::parsable::LangParsable,
};

pub mod conditionnal;
pub mod loops;

#[derive(Debug, Clone)]
pub enum Statement {
    ResultOf(Box<Expression>),

    Conditionnal(Box<Conditionnal>),
    Loop(Loop),
}

impl LangParsable for Statement {
    type PRODUCES = Self;

    fn parse<'script>(
        parser: &crate::parser::parser::LangParser<'_, 'script>,
    ) -> crate::utils::errors::result::LangResult<'script, Self::PRODUCES> {
        unimplemented!()
    }
}

impl LangAstNode<'_> for Statement {}
