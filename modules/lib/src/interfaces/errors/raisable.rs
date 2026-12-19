use std::process::exit;

use crate::utils::script::slice::LangScriptSlice;

pub trait LangRaisable<'script> {
    fn slice(&self) -> &LangScriptSlice<'script>;
    fn name(&self) -> &str;
    fn code(&self) -> i32;

    fn description(&self) -> Option<String> {
        None
    }

    fn details(&self) -> Option<String> {
        None
    }

    fn print(&self) {
        println!(
            "Error : {}",
            self.description().unwrap_or(self.name().to_string())
        );

        if let Some(details) = self.details() {
            println!("{}", details);
        }

        println!(
            "-> At line {} character {}.",
            self.slice().lines()[0] + 1,
            self.slice().line_indexes()[0] + 1
        )
    }

    fn exit(&self) {
        exit(self.code())
    }

    fn raise(&self) {
        self.print();
        self.exit();
    }
}
