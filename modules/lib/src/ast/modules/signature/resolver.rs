use std::{
    env::current_dir,
    path::{Component::RootDir, Path, PathBuf},
};

use config::config::LangConfiguration;

use crate::{
    ast::modules::signature::ModuleSignature,
    utils::script::{
        script::LangScript,
        vendors::{LangScriptVendor, builtin::BuiltinLangScript, file::FileLangScript},
    },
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
        if self.signature.starts_with(".") {
            if let Some(script) = self.from
                && let LangScriptVendor::File(file) = script.vendor()
            {
                return file.path.clone();
            }

            current_dir().unwrap_or(PathBuf::from("/"))
        } else if self.signature.starts_with("/") {
            PathBuf::from(RootDir.as_os_str())
        } else {
            unimplemented!("The module importation system has not been done yet.")
        }
    }

    pub fn resolve(&self) -> Option<ModuleSignature> {
        if self.signature.is_empty() {
            return None;
        }

        let package = Path::new(&self.signature);
        let mut root: PathBuf = self.from();
        root.push(package);

        let signature: ModuleSignature = if root.exists() {
            let main = root.with_file_name("main").with_extension("fly");

            if !main.exists() {
                panic!("No 'main.fly' file found in {}", root.to_string_lossy());
            }

            let file =
                FileLangScript::new(main.to_str().expect("Unable to build a valid ").to_string());
            ModuleSignature::from(&file.vendor())
        } else {
            let builtin = BuiltinLangScript::new(self.signature.clone());
            ModuleSignature::from(&builtin.vendor())
        };

        Some(signature)
    }
}
