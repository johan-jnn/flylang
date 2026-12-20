use crate::parser::{parser::LangParser, result::LangParsingResult};

pub trait LangParsable: Sized {
    type PRODUCES;
    type THROWING;

    fn parse<'script>(
        parser: &mut LangParser<'_, 'script>,
    ) -> LangParsingResult<Self::PRODUCES, Self::THROWING>;
}
