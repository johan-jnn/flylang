use crate::{
    ast::modules::{module::LangModule, repository::ModuleRepository},
    lexer::tokens::wrappers::TokenizedScript,
};

pub struct LangParser<'script> {
    module: LangModule<'script, 'script>,
    modules: &'script ModuleRepository<'script>,
    source: TokenizedScript<'script>,
}

impl<'script> LangParser<'script> {
    pub fn new(
        source: TokenizedScript<'script>,
        repository: &'script ModuleRepository<'_>,
    ) -> Self {
        let module: LangModule<'script, 'script> = LangModule {
            script: source.script,
            defines: vec![],
            exports: vec![],
            imports: vec![],
        };

        Self {
            module,
            modules: &repository,
            source,
        }
    }
}
