use core::cmp::min;

use crate::{
    ast::{
        EntrypointNode,
        modules::{module::LangModule, repository::ModuleRepository},
    },
    lexer::tokens::wrappers::{ScriptToken, TokenizedScript},
    parser::parsable::LangParsable,
    utils::scoping::scoper::Scoper,
};

pub struct LangParser<'parser, 'repository: 'script, 'script> {
    pointer: usize,
    scoper: Scoper,
    module: LangModule<'script, 'repository>,
    modules: &'parser mut ModuleRepository<'repository>,
    source: TokenizedScript<'script>,
}

impl<'parser, 'repository, 'script> LangParser<'parser, 'repository, 'script> {
    #[cfg(feature = "parser")]
    pub fn new(
        source: TokenizedScript<'script>,
        repository: &'parser mut ModuleRepository<'repository>,
    ) -> Self {
        Self {
            pointer: 0,
            scoper: Scoper::new(),
            module: LangModule {
                script: source.script,
                defines: vec![],
                exports: vec![],
                imports: vec![],
            },
            modules: repository,
            source,
        }
    }

    pub fn module(&self) -> &LangModule<'script, 'repository> {
        &self.module
    }

    pub fn modules(&self) -> &ModuleRepository<'repository> {
        self.modules
    }

    pub fn token(&self) -> &ScriptToken<'script> {
        &self.source.tokens[self.pointer]
    }

    pub fn scoper(&self) -> &Scoper {
        &self.scoper
    }

    pub fn scoper_mut(&mut self) -> &mut Scoper {
        &mut self.scoper
    }

    pub fn look_ahead(&self) -> Option<&ScriptToken<'script>> {
        self.source.tokens.get(self.pointer + 1)
    }

    pub fn look_ahead_by(&self, amount: usize) -> &[ScriptToken<'script>] {
        let borned = min(amount, self.source.tokens.len() - self.pointer);
        &self.source.tokens[(self.pointer + 1)..(self.pointer + 1 + borned)]
    }

    pub fn forward(&mut self) -> Option<&ScriptToken<'script>> {
        self.forward_by(1)
    }

    pub fn forward_by(&mut self, amount: usize) -> Option<&ScriptToken<'script>> {
        if self.pointer + amount < self.source.tokens.len() {
            self.pointer += amount;
            Some(self.token())
        } else {
            None
        }
    }

    pub fn backward(&mut self) -> Option<&ScriptToken<'script>> {
        self.backward_by(1)
    }

    pub fn backward_by(&mut self, amount: usize) -> Option<&ScriptToken<'script>> {
        if self.pointer >= amount {
            self.pointer -= amount;
            Some(self.token())
        } else {
            None
        }
    }

    /// Parse the given tokens into a module.
    /// Note that sub-modules will automaticly fill the given repository.
    #[cfg(feature = "parser")]
    pub fn parse(mut self) -> LangModule<'script, 'repository> {
        if self.source.tokens.len() > 0 {
            loop {
                use crate::{
                    parser::result::LangParsingResult::{Error, Node},
                    utils::errors::throwable::LangThrowable,
                };

                let parsed = EntrypointNode::parse(&mut self);
                match parsed {
                    Node(node) => self.module.place(node),
                    Error(err) => err.raise(),
                };

                if self.forward().is_none() {
                    break;
                }
            }
        }

        self.module
    }
}
