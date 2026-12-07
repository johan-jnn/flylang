use lib::lexer::lexer::LangLexer;
use lib::utils::script::vendors::mem_script::MemoryLangScript;

#[cfg(test)]
mod tests {
    use super::*;

    const SCRIPT: &str = "
        hello.bonjour
        0.25

        hello.5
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
