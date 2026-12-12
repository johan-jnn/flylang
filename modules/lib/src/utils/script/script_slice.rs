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
        if slice[1] < slice[0] || slice[1] > script.src().len() {
            Err(ScriptError::InvalidSlice(slice, script.src().len()))
        } else {
            Ok(Self { script, slice })
        }
    }

    pub fn src(&self) -> String {
        self.script.src()[self.slice[0]..self.slice[1]].to_string()
    }

    /// The line number of the [begin; end] of the slice from the slice's source script.
    pub fn lines(&self) -> [usize; 2] {
        // ? Number of '\n' before the slice's indexes
        self.slice.map(|index| {
            self.script.src()[0..index]
                .chars()
                .filter(|c| c == &'\n')
                .count()
        })
    }

    /// The index in the current line of the slice
    pub fn line_indexes(&self) -> [usize; 2] {
        // ? Number of characters before the '\n'
        self.slice.map(|index| {
            if index >= self.script.src().len() {
                return self
                    .script
                    .src()
                    .lines()
                    .last()
                    .expect("Script does not have any line")
                    .len();
            }

            let mut line_index = 0usize;

            while line_index < index {
                let c = self
                    .script
                    .src()
                    .chars()
                    .nth(index - line_index)
                    .expect("Slice's index is not valid from the source script.");

                if c == '\n' {
                    break;
                }

                line_index += 1;
            }

            line_index
        })
    }
}
