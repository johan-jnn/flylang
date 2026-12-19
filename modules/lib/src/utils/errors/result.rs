use crate::utils::errors::error::LangError;

pub type LangResult<'script, Ok> = Result<Ok, LangError<'script>>;
