use std::hash::{DefaultHasher, Hash, Hasher};

use config::config::LangConfiguration;

use crate::{
    ast::modules::module::LangModule,
    utils::script::{script::LangScript, vendors::LangScriptVendor},
};

mod resolver;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ModuleSignature(String);

impl ModuleSignature {
    fn new(signature: String) -> Self {
        Self(signature)
    }

    pub fn resolve(signature: String, using: LangConfiguration) -> Option<Self> {
        resolver::SignatureResolver::new_orphean(signature, using).resolve()
    }
    pub fn resolve_from(
        script: &dyn LangScript,
        signature: String,
        using: LangConfiguration,
    ) -> Option<Self> {
        resolver::SignatureResolver::new_from(script, signature, using).resolve()
    }
}

impl From<&LangModule<'_, '_>> for ModuleSignature {
    fn from(module: &LangModule) -> Self {
        Self::from(&module.script.vendor())
    }
}

impl From<&LangScriptVendor<'_>> for ModuleSignature {
    fn from(vendor: &LangScriptVendor<'_>) -> Self {
        let signature = match vendor {
            LangScriptVendor::BuiltIn(builtin) => format!("builtin:{}", builtin.name),
            LangScriptVendor::File(file) => {
                format!("file:{}", file.path.to_str().unwrap_or("<unknown_path>"))
            }
            LangScriptVendor::Memory(memory) => {
                let mut hasher = DefaultHasher::new();
                memory.hash(&mut hasher);

                format!("memory#{}", hasher.finish())
            }
        };

        Self::new(signature)
    }
}
