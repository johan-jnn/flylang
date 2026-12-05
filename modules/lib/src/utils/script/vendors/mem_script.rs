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
