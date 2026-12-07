use crate::utils::script::{errors::ScriptError, script::LangScript};

#[derive(Debug, Clone)]
pub struct LangScriptSlice<'script> {
    pub script: &'script dyn LangScript,
    pub slice: [usize; 2],
}

impl<'slice> LangScriptSlice<'slice> {
    pub fn new<'script: 'slice>(
        script: &'script dyn LangScript,
        slice: [usize; 2],
    ) -> Result<LangScriptSlice<'slice>, ScriptError> {
        if slice[1] < slice[0] || script.src().len() <= slice[1] {
            Err(ScriptError::InvalidSlice(slice, script.src().len()))
        } else {
            Ok(Self { script, slice })
        }
    }

    pub fn src(&self) -> String {
        self.script.src()[self.slice[0]..self.slice[1]].to_string()
    }
}
