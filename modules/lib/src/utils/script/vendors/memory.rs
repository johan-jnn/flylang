use crate::utils::script::script::LangScript;

#[derive(Debug, Clone)]
pub struct MemoryLangScript {
    src: String,
}

impl LangScript for MemoryLangScript {
    fn src(&self) -> String {
        self.src.clone()
    }
}

impl From<&str> for MemoryLangScript {
    fn from(value: &str) -> Self {
        MemoryLangScript {
            src: value.to_string(),
        }
    }
}
