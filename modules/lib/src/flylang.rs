use std::path::PathBuf;

use config::config::LangConfiguration;

#[cfg(feature = "parser")]
use crate::ast::modules::{module::LangModule, repository::ModuleRepository};
#[cfg(feature = "lexer")]
use crate::utils::script::script::LangScript;
use crate::{
    lexer::{lexer::LangLexer, tokens::wrappers::TokenizedScript},
    utils::script::vendors::file::FileLangScript,
};

#[derive(Debug, Clone)]
pub struct Flylang {
    pub behavior: LangConfiguration,
}

impl Flylang {
    pub fn repository<'process>() -> ModuleRepository<'process> {
        ModuleRepository::new()
    }

    #[cfg(feature = "lexer")]
    pub fn tokenize<'script>(script: &'script dyn LangScript) -> TokenizedScript<'script> {
        LangLexer::new(script).lexify()
    }
    #[cfg(feature = "parser")]
    pub fn parse<'repository: 'script, 'script>(
        tokens: TokenizedScript<'script>,
        repository: &mut ModuleRepository<'repository>,
    ) -> LangModule<'script, 'repository> {
        use crate::parser::parser::LangParser;
        LangParser::new(tokens, repository).parse()
    }

    #[cfg(all(feature = "lexer", feature = "parser"))]
    pub fn parse_script<'repository: 'script, 'script>(
        script: &'script dyn LangScript,
        repository: &mut ModuleRepository<'repository>,
    ) -> LangModule<'script, 'repository> {
        Self::parse(Self::tokenize(script), repository)
    }
}
