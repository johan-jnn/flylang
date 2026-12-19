use crate::{
    ast::{
        EntrypointNode,
        modules::{module::LangModule, repository::ModuleRepository},
    },
    lexer::tokens::wrappers::{ScriptToken, TokenizedScript},
    parser::parsable::LangParsable,
};

pub struct LangParser<'process, 'script> {
    processing: usize,
    module: LangModule<'script, 'process>,
    modules: &'process ModuleRepository<'process>,
    source: TokenizedScript<'script>,
}

impl<'process, 'script> LangParser<'process, 'script> {
    pub fn new(
        source: TokenizedScript<'script>,
        repository: &'process ModuleRepository<'process>,
    ) -> Self {
        Self {
            processing: 0,
            module: LangModule {
                script: source.script,
                defines: vec![],
                exports: vec![],
                imports: vec![],
            },
            modules: &repository,
            source,
        }
    }

    pub fn module(&self) -> &LangModule<'script, 'process> {
        &self.module
    }

    pub fn modules(&self) -> &ModuleRepository<'process> {
        self.modules
    }

    pub fn current(&self) -> &ScriptToken<'script> {
        &self.source.tokens[self.processing]
    }

    pub fn parse(mut self) -> LangModule<'process, 'process> {
        while self.processing < self.source.tokens.len() {
            let parsed = EntrypointNode::parse(&self);
            match parsed {
                Ok(node) => self.module.place(node),
                Err(err) => err.raise(),
            };

            self.processing += 1;
        }

        self.module
    }
}
