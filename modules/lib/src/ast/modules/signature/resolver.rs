use std::{env::current_dir, path::PathBuf};

use config::config::LangConfiguration;

use crate::{
    ast::modules::{module::LangModule, signature::ModuleSignature},
    utils::script::vendors::LangScriptVendor,
};

pub struct SignatureResolver<'module> {
    signature: String,
    config: LangConfiguration,
    /// The eventual module the signature should be resolved from.
    ///
    /// The goal of this is to be able to have relative imports.
    /// If it is `None` or the path cannot be resolved, then we use the
    /// value of the current `pwd`.
    /// And if we cannot use the `pwd`, we start from the root of the file system.
    from: Option<&'module LangModule<'module, 'module>>,
}

impl<'module> SignatureResolver<'module> {
    /* #region Constructors */
    pub fn new(
        signature: String,
        from: Option<&'module LangModule>,
        config: LangConfiguration,
    ) -> Self {
        Self {
            signature,
            config,
            from,
        }
    }
    pub fn new_orphean(signature: String, config: LangConfiguration) -> Self {
        Self::new(signature, None, config)
    }
    pub fn new_from(
        module: &'module LangModule<'module, 'module>,
        signature: String,
        config: LangConfiguration,
    ) -> Self {
        Self::new(signature, Some(module), config)
    }
    /* #endregion */

    fn from(&self) -> PathBuf {
        if let Some(module) = self.from
            && let LangScriptVendor::File(file) = module.script.vendor()
        {
            return file.path.clone();
        }

        current_dir().unwrap_or(PathBuf::from("/"))
    }

    pub fn resolve(&self) -> Option<ModuleSignature> {
        None
    }
}
