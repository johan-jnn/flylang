use std::process::exit;

pub trait LangThrowable {
    /// The name of the error
    fn name(&self) -> &str;
    /// The code used as exit code of that error (default is 1)
    /// Note : If you set this as `0`, the os will not considering this as an error exit code.
    fn code(&self) -> i32 {
        1
    }

    /// The short description of that error.
    fn description(&self) -> Option<String> {
        None
    }

    /// A details of why this error occured (generaly this is context based).
    fn details(&self) -> Option<String> {
        None
    }

    /// Print this error in the terminal
    fn default_print(&self) {
        println!(
            "Error : {}",
            self.description().unwrap_or(self.name().to_string())
        );

        if let Some(details) = self.details() {
            println!("{}", details);
        }
    }

    fn print(&self) {
        self.default_print();
    }

    /// Exit using the `self.code()` returned code value
    fn default_exit(&self) {
        exit(self.code())
    }

    fn exit(&self) {
        self.default_exit();
    }

    /// Calls `self.print()` then `self.exit()`
    fn raise(&self) {
        self.print();
        self.exit();
    }
}
