use crate::utils::script::{
    script::LangScript,
    vendors::{builtin::BuiltinLangScript, file::FileLangScript, memory::MemoryLangScript},
};

pub mod builtin;
pub mod file;
pub mod memory;

#[derive(Debug, Clone)]
pub enum LangScriptVendor<'script> {
    BuiltIn(&'script BuiltinLangScript),
    File(&'script FileLangScript),
    Memory(&'script MemoryLangScript),
}

impl LangScriptVendor<'_> {
    pub fn original(&self) -> &dyn LangScript {
        match self {
            Self::BuiltIn(v) => *v,
            Self::File(v) => *v,
            Self::Memory(v) => *v,
        }
    }
}

impl LangScript for LangScriptVendor<'_> {
    fn vendor(&self) -> LangScriptVendor<'_> {
        self.original().vendor()
    }

    fn chars(&self) -> &Vec<char> {
        self.original().chars()
    }
}
