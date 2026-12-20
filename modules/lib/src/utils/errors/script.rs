use crate::utils::{errors::throwable::LangThrowable, script::slice::LangScriptSlice};

pub struct LangScriptError<'script> {
    pub slice: LangScriptSlice<'script>,
    pub name: &'static str,
    pub code: i32,

    pub description: Option<String>,
    pub details: Option<String>,
}

impl LangThrowable for LangScriptError<'_> {
    fn name(&self) -> &str {
        self.name
    }
    fn code(&self) -> i32 {
        self.code
    }

    fn description(&self) -> Option<String> {
        self.description.clone()
    }
    fn details(&self) -> Option<String> {
        self.details.clone()
    }

    fn print(&self) {
        self.default_print();

        println!(
            "-> At line {} character {}.",
            self.slice.lines()[0] + 1,
            self.slice.line_indexes()[0] + 1
        )
    }
}
