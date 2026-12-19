use std::collections::HashMap;

use crate::ast::modules::{module::LangModule, signature::ModuleSignature};

#[derive(Debug, Clone)]
pub struct ModuleRepository<'repository> {
    modules: HashMap<ModuleSignature, LangModule<'repository, 'repository>>,
}

impl<'repository> ModuleRepository<'repository> {
    pub fn new() -> Self {
        Self {
            modules: HashMap::new(),
        }
    }

    pub fn get(&self, signature: ModuleSignature) -> Option<&LangModule<'repository, 'repository>> {
        self.modules.get(&signature)
    }

    pub fn save(&mut self, module: LangModule<'repository, 'repository>) {
        self.modules.insert(module.signature(), module);
    }

    pub fn amount(&self) -> usize {
        self.modules.len()
    }
}
