use crate::{parser::parser::LangParser, utils::errors::result::LangResult};

pub trait LangParsable: Sized {
    type PRODUCES;

    fn parse<'script>(parser: &LangParser<'_, 'script>) -> LangResult<'script, Self::PRODUCES>;
}
