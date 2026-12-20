use crate::ast::errors::unexpected::UnexpectedToken;
use crate::ast::interfaces::node::LangAstNode;
use crate::parser::result::LangParsingResult::Error;
use crate::utils::errors::script::LangScriptError;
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
    type THROWING<'script> = LangScriptError<'script>;

    fn parse<'script>(
        parser: &mut crate::parser::parser::LangParser<'_, '_, 'script>,
    ) -> crate::parser::result::LangParsingResult<Self::PRODUCES, Self::THROWING<'script>> {
        Error(UnexpectedToken(parser.token()).into())
    }
}

impl LangAstNode<'_> for Statement {}
