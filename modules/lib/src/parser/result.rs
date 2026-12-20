use crate::utils::errors::throwable::LangThrowable;

/// Represents a result of a parser's step.
/// The result is either a node, or a throwable error
pub enum LangParsingResult<Produces, Throws: LangThrowable> {
    Node(Produces),
    Error(Throws),
}
