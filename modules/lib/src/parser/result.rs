use crate::utils::errors::raisable::LangRaisable;

pub type LangParsingResult<Ok: Sized, Err: LangRaisable + Sized> = Result<Ok, Err>;
