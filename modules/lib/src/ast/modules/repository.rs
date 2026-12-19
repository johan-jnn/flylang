use std::collections::HashMap;

use crate::ast::modules::{
    module::{LangModule, Module},
    signature::ModuleSignature,
};

#[derive(Debug, Clone)]
pub struct ModuleRepository<'repository> {
    modules: HashMap<ModuleSignature, LangModule<'repository, 'repository>>,
}

impl<'repository> ModuleRepository<'repository> {
    fn new() -> Self {
        Self {
            modules: HashMap::new(),
        }
    }

    fn get(&self, signature: ModuleSignature) -> Option<&LangModule<'repository, 'repository>> {
        self.modules.get(&signature)
    }

    fn save(&mut self, module: LangModule<'repository, 'repository>) {
        self.modules.insert(module.signature(), module);
    }

    fn amount(&self) -> usize {
        self.modules.len()
    }
}
