use std::process::exit;

use crate::utils::script::script_slice::LangScriptSlice;

pub trait LangRaisable<'script> {
    fn slice(&self) -> &LangScriptSlice<'script>;
    fn code(&self) -> i32;

    fn name() -> &'static str;
    fn details(&self) -> Option<String>;

    fn print(&self) {
        println!("{}", Self::name());

        if let Some(details) = self.details() {
            println!("{}", details);
        }
    }

    fn exit(&self) {
        exit(self.code())
    }

    fn print_then_exit(&self) {
        self.print();
        self.exit();
    }
}
