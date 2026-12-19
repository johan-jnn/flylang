use crate::utils::script::script::LangScript;

#[derive(Debug, Clone, Hash)]
pub struct MemoryLangScript {
    src: Vec<char>,
}

impl LangScript for MemoryLangScript {
    fn vendor(&self) -> super::LangScriptVendor<'_> {
        super::LangScriptVendor::Memory(self)
    }

    fn chars(&self) -> &Vec<char> {
        &self.src
    }
}

impl From<&str> for MemoryLangScript {
    fn from(value: &str) -> Self {
        MemoryLangScript {
            src: value.chars().collect(),
        }
    }
}
