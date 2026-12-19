use crate::{
    ast::{
        definables::{Definable, function::Function},
        modules::{
            export::Export, exported::Exported, import::Import, imported::Imported,
            localizable::ModuleLocalized, signature::ModuleSignature,
        },
    },
    utils::script::script::LangScript,
};

pub struct Module {
    pub content: String,
    pub exports: Vec<Exported>,
    pub imports: Vec<ModuleLocalized<Imported>>,
    pub defines: Vec<Definable>,
    pub main: Option<Function>,
}

pub struct LangModule<'this: 'others, 'others> {
    pub script: &'this dyn LangScript,
    pub defines: Vec<Definable>,
    pub imports: Vec<Import<'others, 'others>>,
    pub exports: Vec<Export<'this, 'others>>,
}

impl LangModule<'_, '_> {
    pub fn signature(&self) -> ModuleSignature {
        ModuleSignature::from(self)
    }
}
