use std::fmt::Debug;

use crate::utils::script::script::LangScript;

#[derive(Clone)]
pub struct BuiltinLangScript {
    pub name: String,
}

impl BuiltinLangScript {
    const EMPTY_SCRIPT: &'static Vec<char> = &vec![];

    pub fn new(name: String) -> Self {
        Self { name }
    }
}

impl LangScript for BuiltinLangScript {
    fn vendor(&self) -> super::LangScriptVendor<'_> {
        super::LangScriptVendor::BuiltIn(self)
    }

    fn chars(&self) -> &Vec<char> {
        Self::EMPTY_SCRIPT
    }
}

impl Debug for BuiltinLangScript {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("<BuiltIn>").field(&self.name).finish()
    }
}
