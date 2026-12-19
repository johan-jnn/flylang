use crate::{
    ast::{
        EntrypointNode,
        modules::{module::LangModule, repository::ModuleRepository},
    },
    lexer::tokens::wrappers::TokenizedScript,
    parser::parsable::LangParsable,
};

pub struct LangParser<'process, 'script> {
    modules: &'process ModuleRepository<'process>,
    source: TokenizedScript<'script>,
}

impl<'repository, 'script> LangParser<'repository, 'script> {
    pub fn new(
        source: TokenizedScript<'script>,
        repository: &'repository ModuleRepository<'repository>,
    ) -> Self {
        Self {
            modules: &repository,
            source,
        }
    }

    pub fn modules(&self) -> &ModuleRepository<'repository> {
        self.modules
    }

    pub fn parse(&mut self) -> LangModule<'script, '_> {
        let mut module = LangModule {
            script: self.source.script,
            defines: vec![],
            exports: vec![],
            imports: vec![],
        };

        loop {
            let parsed = EntrypointNode::parse(self);
            match parsed {
                Ok(node) => module.place(node),
                Err(err) => err.raise(),
            };
        }

        module
    }
}
