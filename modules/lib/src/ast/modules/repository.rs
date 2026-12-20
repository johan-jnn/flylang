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

    pub fn save<'script: 'repository>(
        &mut self,
        module: LangModule<'script, 'repository>,
    ) -> &LangModule<'repository, 'repository> {
        let signature = module.signature();
        self.modules.insert(signature.clone(), module);

        self.get(signature)
            .expect("The module has not been saved for some reason.")
    }

    pub fn amount(&self) -> usize {
        self.modules.len()
    }
}
