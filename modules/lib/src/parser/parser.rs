use crate::{
    ast::modules::{module::LangModule, repository::ModuleRepository},
    lexer::tokens::wrappers::TokenizedScript,
    parser::nodes::{
        interfaces::{factory::LangNodeParserFactory, parser::LangNodeParser},
        node::LangNode,
    },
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

    fn place(node: LangNode, into: &mut LangModule) {}

    pub fn parse(&mut self) -> LangModule<'script, '_> {
        let mut module = LangModule {
            script: self.source.script,
            defines: vec![],
            exports: vec![],
            imports: vec![],
        };

        loop {
            if let Some(parser) = LangNode::search(self) {
                let parsed = parser.parse(self);

                match parsed {
                    Ok(node) => Self::place(node, &mut module),
                    Err(err) => err.raise(),
                };
            } else {
                break;
            }
        }

        module
    }
}
