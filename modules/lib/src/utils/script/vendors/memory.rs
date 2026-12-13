use crate::utils::script::script::LangScript;

#[derive(Debug, Clone)]
pub struct MemoryLangScript {
    src: Vec<char>,
}

impl LangScript for MemoryLangScript {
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
