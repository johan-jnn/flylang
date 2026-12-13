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
        if slice[1] < slice[0] || slice[1] > script.chars().len() {
            Err(ScriptError::InvalidSlice(slice, script.chars().len()))
        } else {
            Ok(Self { script, slice })
        }
    }

    pub fn chars(&self) -> Vec<char> {
        self.script.chars()[self.slice[0]..self.slice[1]].to_vec()
    }

    pub fn content(&self) -> String {
        self.chars().iter().collect()
    }

    /// The line number of the [begin; end] of the slice from the slice's source script.
    pub fn lines(&self) -> [usize; 2] {
        // ? Number of '\n' before the slice's indexes
        self.slice.map(|index| {
            self.script.chars()[..index]
                .iter()
                .filter(|c| *c == &'\n')
                .count()
        })
    }

    /// The index in the current line of the slice
    pub fn line_indexes(&self) -> [usize; 2] {
        // ? Number of characters before the previous '\n'
        self.slice.map(|index| {
            if index >= self.script.content().len() {
                return self
                    .script
                    .content()
                    .lines()
                    .last()
                    .expect("Script does not have any line")
                    .len();
            }

            let mut line_index = 0usize;
            while line_index < index {
                let c = self
                    .script
                    .chars()
                    .iter()
                    .nth(index - line_index - 1)
                    .expect("Slice's index is not valid from the source script.");

                if c == &'\n' {
                    break;
                }

                line_index += 1;
            }

            line_index
        })
    }
}
