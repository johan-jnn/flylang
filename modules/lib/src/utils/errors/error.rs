use std::process::exit;

use crate::utils::script::slice::LangScriptSlice;

pub struct LangError<'script> {
    pub slice: &'script LangScriptSlice<'script>,
    pub name: &'static str,
    pub code: i32,

    pub description: Option<String>,
    pub details: Option<String>,
}

impl LangError<'_> {
    pub fn print(&self) {
        println!(
            "Error : {}",
            self.description.as_ref().unwrap_or(&self.name.to_string())
        );

        if let Some(details) = &self.details {
            println!("{}", details);
        }

        println!(
            "-> At line {} character {}.",
            self.slice.lines()[0] + 1,
            self.slice.line_indexes()[0] + 1
        )
    }

    pub fn exit(&self) {
        exit(self.code)
    }

    pub fn raise(&self) {
        self.print();
        self.exit();
    }
}
