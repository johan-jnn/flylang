use std::{env::current_dir, path::PathBuf};

use config::config::LangConfiguration;

use crate::{
    ast::modules::{module::LangModule, signature::ModuleSignature},
    utils::script::{script::LangScript, vendors::LangScriptVendor},
};

#[derive(Debug, Clone)]
pub struct SignatureResolver<'script> {
    signature: String,
    config: LangConfiguration,
    /// The eventual script the signature should be resolved from.
    ///
    /// The goal of this is to be able to have relative imports.
    /// If it is `None` or the path cannot be resolved, then we use the
    /// value of the current `pwd`.
    /// And if we cannot use the `pwd`, we start from the root of the file system.
    from: Option<&'script dyn LangScript>,
}

impl<'script> SignatureResolver<'script> {
    /* #region Constructors */
    pub fn new(
        signature: String,
        from: Option<&'script dyn LangScript>,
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
        module: &'script dyn LangScript,
        signature: String,
        config: LangConfiguration,
    ) -> Self {
        Self::new(signature, Some(module), config)
    }
    /* #endregion */

    fn from(&self) -> PathBuf {
        if let Some(script) = self.from
            && let LangScriptVendor::File(file) = script.vendor()
        {
            return file.path.clone();
        }

        current_dir().unwrap_or(PathBuf::from("/"))
    }

    pub fn resolve(&self) -> Option<ModuleSignature> {
        None
    }
}
