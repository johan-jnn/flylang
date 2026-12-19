use lib::lexer::lexer::LangLexer;

#[cfg(test)]
mod tests {
    use std::env::current_dir;

    use lib::utils::script::{script::LangScript, vendors::file::FileLangScript};

    use super::*;

    fn script() -> Box<dyn LangScript> {
        // MemoryLangScript::from(SCRIPT)
        let mut script = FileLangScript::new(format!(
            "{}/{}",
            current_dir().expect("No pwd available").to_string_lossy(),
            "./tests/nesting.fly"
        ));
        script.read();

        Box::new(script)
    }

    #[test]
    fn lexer() {
        let script = script();
        let mut lexer = LangLexer::new(script.as_ref());

        let tokenized = lexer.lexify();

        for token in tokenized.tokens {
            println!(
                "{:?} from {}:{} to {}:{} {:?}",
                token.token,
                token.loc.lines()[0] + 1,
                token.loc.line_indexes()[0],
                token.loc.lines()[1] + 1,
                token.loc.line_indexes()[1],
                token.loc.content()
            );
        }
    }
}
