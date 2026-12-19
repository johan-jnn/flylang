use crate::{parser::parser::LangParser, utils::errors::result::LangResult};

pub trait LangNodeParser {
    type PRODUCES;

    fn parse<'script>(
        &self,
        parser: &LangParser<'_, 'script>,
    ) -> LangResult<'script, Self::PRODUCES>;
}
