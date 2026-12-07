use lib::lexer::lexer::LangLexer;
use lib::utils::script::vendors::mem_script::MemoryLangScript;

#[cfg(test)]
mod tests {
    use super::*;

    const SCRIPT: &str = "
        fn add(a, b,
            return a.to_int() + .b
        )

        cs Dog(

        )

        result: add(.25, 85)
    ";

    fn script() -> MemoryLangScript {
        MemoryLangScript::from(SCRIPT)
    }

    #[test]
    fn lexer() {
        let script = script();
        let mut lexer = LangLexer::new(&script);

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
