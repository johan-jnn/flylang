#[cfg(feature = "ast")]
pub trait LangParsable {
    fn test() -> usize;
    fn parse() -> Self;
}
