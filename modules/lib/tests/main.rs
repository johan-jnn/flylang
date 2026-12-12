use lib::lexer::lexer::LangLexer;

#[cfg(test)]
mod tests {
    use std::env::current_dir;

    use lib::utils::script::{script::LangScript, vendors::file_script::FileLangScript};

    use super::*;

    const SCRIPT: &str = "
        \"Hello les .je je sui &(hello)\"
    ";

    fn script() -> Box<dyn LangScript> {
        // MemoryLangScript::from(SCRIPT)
        let mut script = FileLangScript::new(format!(
            "{}/{}",
            current_dir().expect("No pwd available").to_string_lossy(),
            "./tests/script.fly"
        ));
        script.read();

        Box::new(script)
    }

    #[test]
    fn lexer() {
        let script = script();
        let mut lexer = LangLexer::new(script.as_ref());

        let tokens = lexer.lexify();

        for token in tokens {
            println!(
                "{:?} from {}:{} to {}:{} {:?}",
                token.token,
                token.loc.lines()[0] + 1,
                token.loc.line_indexes()[0],
                token.loc.lines()[1] + 1,
                token.loc.line_indexes()[1],
                token.loc.src()
            );
        }
    }
}
