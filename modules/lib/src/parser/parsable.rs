use crate::{
    parser::{parser::LangParser, result::LangParsingResult},
    utils::errors::throwable::LangThrowable,
};

/// Represents something that could be parsed, but could
/// also throw some errors.
pub trait LangParsable: Sized {
    type PRODUCES;
    type THROWING<'script>: LangThrowable;

    fn parse<'script>(
        parser: &mut LangParser<'_, '_, 'script>,
    ) -> LangParsingResult<Self::PRODUCES, Self::THROWING<'script>>;
}
