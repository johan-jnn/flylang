use lib::lexer::lexer::LangLexer;

#[cfg(test)]
mod tests {
    use std::{env::current_dir, path::PathBuf};

    use lib::{
        ast::modules::repository::ModuleRepository,
        parser::parser::LangParser,
        utils::script::{script::LangScript, vendors::file::FileLangScript},
    };

    use super::*;

    fn script() -> Box<dyn LangScript> {
        let path = format!(
            "{}/{}",
            current_dir().expect("No pwd available").to_string_lossy(),
            "./tests/nesting.fly"
        );

        let mut script = FileLangScript::new(PathBuf::from(path));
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

    #[test]
    fn parser() {
        let script = script();
        let tokenized = LangLexer::new(script.as_ref()).lexify();
        let mut repository = ModuleRepository::new();
        let root_module = LangParser::new(tokenized, &mut repository).parse();

        dbg!(root_module);
    }
}
