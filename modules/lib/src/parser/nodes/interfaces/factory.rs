use crate::parser::{nodes::interfaces::parser::LangNodeParser, parser::LangParser};

pub trait LangNodeParserFactory: Sized {
    type USING: LangNodeParser;

    fn search(parser: &LangParser<'_, '_>) -> Option<Self::USING>;
}
