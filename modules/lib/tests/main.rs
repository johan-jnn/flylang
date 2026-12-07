use lib::lexer::lexer::LangLexer;
use lib::utils::script::vendors::mem_script::MemoryLangScript;

#[cfg(test)]
mod tests {
    use super::*;

    const SCRIPT: &str = "
        fn add(a, b,
            return a.to_int() + b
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
                "{:?} {:?} {:?}",
                token.token,
                token.loc.slice,
                token.loc.src()
            );
        }
    }
}
