use crate::{
    ast::statements::Statement,
    parser::nodes::interfaces::{factory::LangNodeParserFactory, parser::LangNodeParser},
};

pub struct LangNode(Statement);

impl LangNode {
    pub fn value(&self) -> &Statement {
        &self.0
    }
}

impl LangNodeParserFactory for LangNode {
    type USING = LangStatementParser;

    fn search(parser: &crate::parser::parser::LangParser<'_, '_>) -> Option<Self::USING> {
        Some(LangStatementParser())
    }
}

pub struct LangStatementParser();

impl LangNodeParser for LangStatementParser {
    type PRODUCES = LangNode;

    fn parse<'script>(
        &self,
        parser: &crate::parser::parser::LangParser<'_, 'script>,
    ) -> crate::utils::errors::result::LangResult<'script, Self::PRODUCES> {
        todo!("The parsing is not yet implemented.")
    }
}
