use std::{fs::read_to_string, path::PathBuf};

use crate::utils::script::script::LangScript;

#[derive(Debug, Clone)]
pub struct FileLangScript {
    src: Option<String>,
    pub path: PathBuf,
}

impl LangScript for FileLangScript {
    fn src(&self) -> String {
        if let Some(content) = &self.src {
            return content.clone();
        } else {
            panic!("File has not been read.")
        }
    }
}

impl FileLangScript {
    pub fn new(path: String) -> Self {
        Self {
            src: None,
            path: PathBuf::from(path),
        }
    }

    pub fn read(&mut self) {
        let result = read_to_string(&self.path);
        if let Ok(content) = result {
            self.src.replace(content);
        }
    }
}
