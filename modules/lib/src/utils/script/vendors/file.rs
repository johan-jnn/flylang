use std::{fs::read_to_string, path::PathBuf};

use crate::utils::script::script::LangScript;

#[derive(Debug, Clone)]
pub struct FileLangScript {
    src: Option<Vec<char>>,
    /// This must represent an absolute path to the file
    pub path: PathBuf,
}

impl LangScript for FileLangScript {
    fn vendor(&self) -> super::LangScriptVendor<'_> {
        super::LangScriptVendor::File(self)
    }

    fn chars(&self) -> &Vec<char> {
        if let Some(content) = &self.src {
            return content;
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
            self.src.replace(content.chars().collect());
        }
    }
}
